//! Warning: the following code is AI Slop.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::Mutex;

use winsafe::co;
use winsafe::gui;
use winsafe::msg;
use winsafe::prelude::*;
use winsafe::{self as w};

const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;
const EM_EXLIMITTEXT: u32 = 0x0400 + 53;
const EM_SETCHARFORMAT: u32 = 0x0400 + 68;
const SCF_SELECTION: usize = 0x0001;
const CFM_COLOR: u32 = 0x4000_0000;
const CFM_FACE: u32 = 0x2000_0000;
const CFM_SIZE: u32 = 0x8000_0000;
const WM_APPEND: u32 = 0x8000 + 1; // WM_APP + 1

struct Append<'a> {
    text: &'a str,
    color: w::COLORREF,
}

#[repr(C)]
struct CharFormatW {
    cb_size: u32,
    mask: u32,
    effects: u32,
    height: i32, // twips: points * 20
    offset: i32,
    text_color: u32, // 0x00BBGGRR
    charset: u8,
    pitch_and_family: u8,
    face_name: [u16; 32],
}

unsafe fn send(hwnd: &w::HWND, msg_id: u32, wparam: usize, lparam: isize) -> isize {
    unsafe { hwnd.SendMessage(msg::Wm { msg_id: co::WM::from_raw(msg_id), wparam, lparam }) }
}

unsafe fn write(hwnd: &w::HWND, text: &str, color: w::COLORREF) {
    let mut format = CharFormatW {
        cb_size: std::mem::size_of::<CharFormatW>() as u32,
        mask: CFM_COLOR | CFM_FACE | CFM_SIZE,
        effects: 0,
        height: 9 * 20,
        offset: 0,
        text_color: u32::from(color),
        charset: 0,
        pitch_and_family: 0,
        face_name: [0; 32],
    };
    for (dst, src) in format.face_name.iter_mut().zip("Segoe UI".encode_utf16()) {
        *dst = src;
    }
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();

    unsafe {
        send(hwnd, EM_SETSEL, i32::MAX as usize, i32::MAX as isize); // caret to the end
        send(hwnd, EM_SETCHARFORMAT, SCF_SELECTION, &raw const format as isize);
        send(hwnd, EM_REPLACESEL, 0, wide.as_ptr() as isize);
        send(hwnd, co::WM::VSCROLL.raw(), 7, 0); // SB_BOTTOM
    }
}

enum State {
    Pending(Vec<(String, w::COLORREF)>), // appended before the control existed
    Ready(isize),                        // host window handle
    Closed,
}

#[derive(Clone)]
pub struct ColoredLog {
    state: Arc<Mutex<State>>,
}

impl ColoredLog {
    pub fn new(
        parent: &(impl GuiParent + 'static),
        position: (i32, i32),
        size: (i32, i32),
        resize_behavior: (gui::Horz, gui::Vert),
    ) -> Self {
        // Registers the RICHEDIT50W class; must stay loaded, so never freed.
        std::mem::forget(w::HINSTANCE::LoadLibrary("Msftedit.dll").expect("Msftedit.dll"));

        let host = gui::WindowControl::new(parent, gui::WindowControlOpts {
            position,
            size,
            resize_behavior,
            ..Default::default()
        });
        let edit = Rc::new(RefCell::new(None::<w::HWND>));

        let state = Arc::new(Mutex::new(State::Pending(Vec::new())));
        // Capturing `host2` here also keeps the host object alive.
        let (host2, edit2, state2) = (host.clone(), Rc::clone(&edit), Arc::clone(&state));
        host.on().wm_create(move |_| {
            let rc = host2.hwnd().GetClientRect()?;
            let hwnd = unsafe {
                w::HWND::CreateWindowEx(
                    co::WS_EX::CLIENTEDGE,
                    w::AtomStr::from_str("RICHEDIT50W"),
                    None,
                    co::WS::CHILD
                        | co::WS::VISIBLE
                        | co::WS::TABSTOP
                        | co::WS::VSCROLL
                        | (co::ES::MULTILINE | co::ES::READONLY | co::ES::AUTOVSCROLL).into(),
                    w::POINT::new(),
                    w::SIZE::with(rc.right, rc.bottom),
                    Some(host2.hwnd()),
                    w::IdMenu::Id(1),
                    &host2.hwnd().hinstance(),
                    None,
                )?
            };
            unsafe { send(&hwnd, EM_EXLIMITTEXT, 0, 4 * 1024 * 1024) };
            let ready = State::Ready(host2.hwnd().ptr() as isize);
            let previous = std::mem::replace(&mut *state2.lock().unwrap(), ready);
            if let State::Pending(queued) = previous {
                for (text, color) in queued {
                    unsafe { write(&hwnd, &text, color) };
                }
            }
            *edit2.borrow_mut() = Some(hwnd);
            Ok(0)
        });

        let edit2 = Rc::clone(&edit);
        host.on().wm_size(move |p| {
            if let Some(hwnd) = edit2.borrow().as_ref() {
                hwnd.MoveWindow(w::POINT::new(), p.client_area, true)?;
            }
            Ok(())
        });

        // Runs on the UI thread, so appends from different threads can't interleave.
        let edit2 = edit;
        host.on().wm(unsafe { co::WM::from_raw(WM_APPEND) }, move |p| {
            // Sound because append() blocks in SendMessage while we read this.
            let req = unsafe { &*(p.lparam as *const Append) };
            if let Some(hwnd) = edit2.borrow().as_ref() {
                unsafe { write(hwnd, req.text, req.color) };
            }
            Ok(0)
        });

        let state2 = Arc::clone(&state);
        host.on().wm_nc_destroy(move || {
            *state2.lock().unwrap() = State::Closed;
            Ok(())
        });

        Self { state }
    }

    /// Appends text in the given color. Callable from any thread.
    pub fn append(&self, text: &str, color: w::COLORREF) {
        let ptr = match &mut *self.state.lock().unwrap() {
            State::Pending(queued) => return queued.push((text.to_owned(), color)),
            State::Ready(ptr) => *ptr,
            State::Closed => return,
        }; // unlocked here: never hold the lock across SendMessage

        let host = unsafe { w::HWND::from_ptr(ptr as *mut std::ffi::c_void) };
        let req = Append { text, color };
        unsafe { send(&host, WM_APPEND, 0, &raw const req as isize) };
    }
}
