//! A very simple GUI to operate LibGM.
//! For now, this can literally do nothing except report errors.
#![windows_subsystem = "windows"]
#![allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)] // callbacks need that signature

mod colored_log;
mod updater;

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use winsafe as w;
use winsafe::co;
use winsafe::gui;
use winsafe::prelude::*;

use crate::colored_log::ColoredLog;
use crate::updater::IS_GITHUB_BUILD;
use crate::updater::restart;
use crate::updater::update;

const GIT_VERSION: &str = git_version::git_version!();

static LOADING: AtomicBool = AtomicBool::new(false);
static UPDATED: AtomicBool = AtomicBool::new(false);
static LOAD_LENIENT: AtomicBool = AtomicBool::new(false);
static LOG_VERBOSE: AtomicBool = AtomicBool::new(false);

const ACC_OPEN: u16 = 1001;

// replace this with a constant when const traits are supported
fn label_window_style() -> co::WS {
    co::WS::CHILD
        | co::WS::VISIBLE
        | co::WS::TABSTOP
        | co::WS::GROUP
        | co::WS::VSCROLL
        | co::WS::CLIPSIBLINGS
}

fn main() {
    set_panic_hook();
    let wnd: gui::WindowMain = init_wnd();
    init_logger(&wnd);

    let cb_verbose = gui::CheckBox::new(&wnd, gui::CheckBoxOpts {
        text: "&Verbose logging",
        position: gui::dpi(380, 70),
        size: gui::dpi(150, 40),
        resize_behavior: (gui::Horz::Repos, gui::Vert::None),
        ..Default::default()
    });
    let cb_lenient = gui::CheckBox::new(&wnd, gui::CheckBoxOpts {
        text: "&Lenient",
        position: gui::dpi(310, 70),
        size: gui::dpi(60, 40),
        resize_behavior: (gui::Horz::Repos, gui::Vert::None),
        ..Default::default()
    });
    let _label_version = gui::Label::new(&wnd, gui::LabelOpts {
        text: GIT_VERSION,
        position: gui::dpi(380, 10),
        size: gui::dpi(110, 30),
        control_style: co::SS::RIGHT,
        resize_behavior: (gui::Horz::Repos, gui::Vert::None),
        ..Default::default()
    });
    let btn_open = gui::Button::new(&wnd, gui::ButtonOpts {
        text: "&Open",
        position: gui::dpi(10, 10),
        ..Default::default()
    });
    if IS_GITHUB_BUILD {
        let btn_update = gui::Button::new(&wnd, gui::ButtonOpts {
            text: "&Update",
            position: gui::dpi(100, 10),
            ..Default::default()
        });
        let btn_update2 = btn_update.clone();
        btn_update.on().bn_clicked(move || update_button_clicked(&btn_update2));
    }
    let label_path = gui::Label::new(&wnd, gui::LabelOpts {
        text: "No file loaded",
        position: gui::dpi(10, 50),
        control_style: co::SS::NOPREFIX | co::SS::LEFT,
        size: gui::dpi(490, 30),
        window_style: label_window_style(),
        resize_behavior: (gui::Horz::Resize, gui::Vert::None),
        ..Default::default()
    });
    let label_status = gui::Label::new(&wnd, gui::LabelOpts {
        text: "Status: Idle",
        position: gui::dpi(10, 67),
        size: gui::dpi(100, 30),
        ..Default::default()
    });

    // attach our events
    let window = MyWindow { wnd, btn_open, label_status, label_path, cb_verbose };

    let window2 = window.clone();
    window.wnd.on().wm_drop_files(move |p| file_dropped(p, &window2));

    let window2 = window.clone();
    window.btn_open.on().bn_clicked(move || open_button_clicked(&window2));

    let btn_open = window.btn_open.clone();
    window.wnd.on().wm_command_acc_menu(ACC_OPEN, move || {
        btn_open.trigger_click();
        Ok(())
    });

    let cb_verbose = window.cb_verbose.clone();
    window.cb_verbose.on().bn_clicked(move || {
        let verbose: bool = cb_verbose.is_checked();
        LOG_VERBOSE.store(verbose, Ordering::Relaxed);
        log::set_max_level(if verbose { log::LevelFilter::Trace } else { log::LevelFilter::Debug });
        Ok(())
    });

    let cb_lenient2 = cb_lenient.clone();
    cb_lenient.on().bn_clicked(move || {
        LOAD_LENIENT.store(cb_lenient2.is_checked(), Ordering::Relaxed);
        Ok(())
    });

    if let Err(error) = window.wnd.run_main(None) {
        let error = format!("Error in UI loop:\n{error}");
        log::error!("{error}");
        fatal(error);
    }
}

fn set_panic_hook() {
    std::panic::set_hook(Box::new(move |info| {
        let payload: &str = info.payload_as_str().unwrap_or("<non-string panic payload>");
        let msg = if let Some(loc) = info.location() {
            format!("Panic at {loc} (commit {GIT_VERSION}):\n{payload}")
        } else {
            format!("Panic (commit {GIT_VERSION}):\n{payload}")
        };
        log::error!("{msg}");
        fatal(msg);
    }));
}

fn init_wnd() -> gui::WindowMain {
    let accel = w::HACCEL::CreateAcceleratorTable(&[w::ACCEL {
        fVirt: co::ACCELF::CONTROL | co::ACCELF::VIRTKEY,
        key: co::VK::CHAR_O,
        cmd: ACC_OPEN,
    }])
    .expect("failed to create accel table");

    let wnd = gui::WindowMain::new(gui::WindowMainOpts {
        title: "LibGM",
        size: gui::dpi(500, 500),
        style: co::WS::CAPTION
            | co::WS::SYSMENU
            | co::WS::CLIPCHILDREN
            | co::WS::BORDER
            | co::WS::VISIBLE
            | co::WS::MINIMIZEBOX
            | co::WS::MAXIMIZEBOX
            | co::WS::SIZEBOX,
        ex_style: co::WS_EX::ACCEPTFILES,
        class_name: "BioTomateDE.LibGM.WinGUI",
        class_icon: gui::Icon::Id(1),
        accel_table: Some(accel),
        ..Default::default()
    });
    wnd.on().wm_get_min_max_info(|p| {
        let (cx, cy) = gui::dpi(400, 200);
        p.info.ptMinTrackSize = w::POINT::with(cx, cy);
        Ok(())
    });
    let wnd2 = wnd.clone();
    wnd.on().wm_create(move |_| {
        wnd2.hwnd().SetForegroundWindow();
        Ok(0)
    });
    wnd
}

fn init_logger(wnd: &gui::WindowMain) {
    let logbox = ColoredLog::new(
        wnd,
        gui::dpi(10, 110),
        gui::dpi(480, 380),
        (gui::Horz::Resize, gui::Vert::Resize),
    );

    _ = log::set_boxed_logger(Box::new(Logger { logbox }));
    log::set_max_level(log::LevelFilter::Trace);
}

fn update_button_clicked(btn_update: &gui::Button) -> w::AnyResult<()> {
    if UPDATED.load(Ordering::Relaxed) {
        // Restart now
        let Err(error) = restart();
        log::error!("{}", report_anyhow(&error));
        return Ok(());
    }
    _ = btn_update.hwnd().EnableWindow(false);
    log::info!("Checking for updates...");
    let btn_update3 = btn_update.clone();
    std::thread::spawn(move || {
        match update() {
            Ok(false) => log::info!("Already up to date."),
            Ok(true) => {
                UPDATED.store(true, Ordering::Relaxed);
                log::info!("Updated successfully! Restart to use the new version.");
                _ = btn_update3.hwnd().SetWindowText("&Restart now");
            }
            Err(e) => log::error!("{}", report_anyhow(&e.context("failed to update"))),
        }
        btn_update3.hwnd().EnableWindow(true);
    });
    Ok(())
}

fn file_dropped(p: w::msg::WmDropFiles, window: &MyWindow) -> w::AnyResult<()> {
    for dropped_file in p.hdrop.DragQueryFile()? {
        let path: String = dropped_file?;
        let meta = match std::fs::metadata(&path) {
            Ok(meta) => meta,
            Err(error) => {
                log::error!("Could not fetch metadata of dropped file `{path}`: {error}");
                continue;
            }
        };
        if !meta.is_file() {
            log::warn!("Ignoring dropped non-file {path}");
            continue;
        }
        // TODO: allow loading multiple files in a queue?
        return doohickey(path, window.clone());
    }
    Ok(())
}

fn open_button_clicked(window: &MyWindow) -> w::AnyResult<()> {
    log::debug!("Opening file picker");
    let dialog = w::CoCreateInstance::<w::IFileOpenDialog>(
        &co::CLSID::FileOpenDialog,
        None::<&w::IUnknown>,
        co::CLSCTX::INPROC_SERVER,
    )?;
    dialog.SetFileTypes(&[
        ("GameMaker data files", "*.win;*.unx;*.droid;*.ios;audiogroup*.dat"),
        ("All files", "*.*"),
    ])?;
    dialog.SetOptions(dialog.GetOptions()? | co::FOS::FORCEFILESYSTEM)?;
    if !dialog.Show(window.wnd.hwnd())? {
        // User closed the file picker
        return Ok(());
    }
    let path = dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?;
    log::debug!("File picker path: {path}");
    doohickey(path, window.clone())
}

#[derive(Clone)]
pub struct MyWindow {
    wnd: gui::WindowMain, // responsible for managing the window
    btn_open: gui::Button,
    label_status: gui::Label,
    label_path: gui::Label,
    cb_verbose: gui::CheckBox,
}

struct Logger {
    logbox: ColoredLog,
}

impl log::Log for Logger {
    fn log(&self, record: &log::Record<'_>) {
        let verbose = LOG_VERBOSE.load(Ordering::Relaxed);
        if let Some(path) = record.module_path()
            && !verbose
            && (path.starts_with("rustls") || path.starts_with("ureq"))
        {
            return;
        }

        let message: String = record.args().to_string();
        let level = record.level();
        let (ansi_color, win_color) = match level {
            log::Level::Error => ("\x1B[31m", w::COLORREF::from_rgb(220, 0, 0)),
            log::Level::Warn => ("\x1B[33m", w::COLORREF::from_rgb(187, 187, 0)),
            log::Level::Info => ("\x1B[36m", w::COLORREF::from_rgb(0, 0, 0)),
            log::Level::Debug => ("", w::COLORREF::from_rgb(0, 69, 187)),
            log::Level::Trace => ("\x1B[2m", w::COLORREF::from_rgb(100, 100, 100)),
        };
        let text = if verbose {
            let brackets = if let Some(path) = record.module_path() {
                format!("{level} @ {path}")
            } else {
                level.to_string()
            };
            println!("{ansi_color}\x1B[1m[{brackets}]\x1B[22m {message}\x1B[0m");
            format!("[{brackets}] {}\r\n", message.replace('\n', "\r\n"))
        } else {
            println!("{ansi_color}{message}\x1B[0m");
            format!("{}\r\n", message.replace('\n', "\r\n"))
        };
        self.logbox.append(&text, win_color);
    }

    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn flush(&self) {}
}

fn fatal(message: impl core::fmt::Display) {
    let message = &format!("{message}\n\n(Press Ctrl+C to copy)");
    _ = w::HWND::NULL.MessageBox(message, "Fatal LibGM Error", co::MB::ICONERROR);
}

#[inline]
fn load_data_file(path: impl AsRef<Path>) -> bool {
    load_data_file_(path.as_ref())
}

fn load_data_file_(path: &Path) -> bool {
    log::info!("Loading data file {}", path.display());
    let lenient = LOAD_LENIENT.load(Ordering::Relaxed);
    let mut loader = libgm::wad::load::LoadingOptions::default().strict(!lenient);
    let data = match loader.load_file(path) {
        Ok(gmdata) => gmdata,
        Err(error) => {
            log::error!("{}\n", error.chain());
            return false;
        }
    };
    if let Err(error) = data.validate_names() {
        log::warn!("{}", error.chain());
    }

    let g = &data.general_info;
    let s = &data.strings;
    log::info!("Successfully loaded data file!");
    log::info!("===================================");
    log::info!("Display Name: {}", g.display_name.display(s));
    log::info!("Game Name: {}", g.game_name.display(s));
    log::info!("Runner Name: {}", g.runner_file_name.display(s));
    log::info!("Version: {} (IDE {}, WAD {})", data.meta.version, g.ide_version, g.wad_version);
    if let Ok(ts) = jiff::Timestamp::new(g.creation_timestamp as i64, 0) {
        log::info!("Created at: {ts}");
    } else {
        log::info!("Created at: {} seconds after 1970-01-01T00:00:00Z", g.creation_timestamp);
    }
    log::info!("Window dimensions: {}x{}", g.window_width, g.window_height);
    log::info!("Config: {}", g.config.display(s));
    log::info!("Last instance/tile ID: {}, {}", g.last_instance_id, g.last_tile_id);
    log::info!("Room count: {}", g.room_order.len());
    if g.debugger_enabled {
        log::info!("GameMaker debugger is enabled");
    }
    if g.debugger_port != 0 {
        log::info!("Debugger Port: {}", g.debugger_port);
    }
    if g.steam_appid != 0 {
        log::info!("Steam App ID: {}", g.steam_appid);
    }
    log::info!("===================================\n");
    true
}

fn doohickey(path: String, window: MyWindow) -> w::AnyResult<()> {
    if LOADING.swap(true, Ordering::AcqRel) {
        log::debug!("Ignoring file `{path}` because a data file is currently loading");
        return Ok(());
    }
    let MyWindow { wnd, btn_open, label_status, label_path, .. } = window;
    btn_open.hwnd().EnableWindow(false);
    label_status.hwnd().SetWindowText("Status: Loading")?;
    label_path.hwnd().SetWindowText(&path)?;

    let wnd2 = wnd.clone();
    wnd.spawn_thread(move || {
        let success: bool = load_data_file(path);
        wnd2.run_ui_thread(move || {
            btn_open.hwnd().EnableWindow(true);
            let status = if success { "Status: Success" } else { "Status: Failure" };
            label_status.hwnd().SetWindowText(status)?;
            LOADING.store(false, Ordering::Relaxed);
            Ok(())
        });
        Ok(())
    });
    Ok(())
}

fn report_anyhow(error: &anyhow::Error) -> String {
    use std::fmt::Write;
    let mut string = error.to_string();
    for source in error.chain().skip(1) {
        _ = write!(string, "\n> {source}");
    }
    string
}
