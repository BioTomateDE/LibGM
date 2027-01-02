// SPDX-License-Identifier: GPL-3.0-only

mod actions;
mod cli;
mod diff;
mod dir;
mod dump;
mod tests;

use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;

use libgm::gml::Code;
use libgm::log::LogLevel;
use libgm::prelude::*;
use libgm::wad::data::GMData;
use libgm::wad::load::LoadingOptions;

use self::cli::Args;
use self::diff::print_diffs;

fn logger(error: Error, level: LogLevel) {
    match level {
        LogLevel::Info => log_info(error),
        LogLevel::Warn => log_warn(error),
    }
}

fn log_info(message: impl Into<Error>) {
    println!("\x1B[1m[INFO]\x1B[22m {}", message.into());
}

fn log_warn(message: impl Into<Error>) {
    println!("\x1B[33;1m[WARN]\x1B[22m {}\x1B[0m", message.into());
}

fn log_error(message: impl Into<Error>) {
    println!("\x1B[31;1m[ERROR]\x1B[22m {}\x1B[0m", message.into());
}

#[clippy::format_args]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::log_info(err!($($arg)*))
    };
}
use info;

fn handle_file(path: &Path, args: &Args) -> Result<Duration> {
    info!("Loading data file {}", path.display());
    let mut loader = LoadingOptions::default().strict(!args.lenient).with_logger(logger);
    let begin = Instant::now();
    let mut data: GMData = loader.load_file(path)?;
    let time = begin.elapsed();
    if args.bench {
        info!("Loading data took {time:.2?}");
    }

    if args.info {
        dump::print_info(&data);
    }

    for action in &args.actions {
        action.perform(&mut data)?;
    }

    tests::perform(&data, &args.tests, path)?;

    for data_file2 in &args.diffs {
        info!("Diffing with data file {}", data_file2.display());
        let data2: GMData = loader.load_file(data_file2)?;
        print_diffs(&data, &data2);
    }

    if !args.codes.is_empty() {
        disassemble_codes(&args.codes, &data).ctx("disassembling code entries")?;
    }
    if args.dump_sprites {
        dump::dump_sprites(&data)?;
    }
    if args.dump_texture_pages {
        dump::dump_texture_pages(&data)?;
    }

    // dbg!(&data);

    // std::fs::create_dir_all("asm").unwrap();
    // for c in &data.codes.elems {
    //     let n = data.strings.by_ref(c.name)?;
    //     let asm = disassemble_code(c, &data)?;
    //     std::fs::write(format!("asm/{n}.txt"), asm).unwrap();
    // }

    // std::fs::create_dir_all("sounds").unwrap();
    // for snd in data.sounds.elements() {
    //     let name = data.strings.by_ref(snd.name)?;
    //     if snd.audio_file.is_none() {
    //         continue;
    //     }
    //     let audio = data.audios.by_ref(snd.audio_file)?;
    //     std::fs::write(format!("sounds/{name}.wav"), &audio.audio_data).unwrap();
    // }

    if let Some(out_file) = &args.out {
        info!("Encoding data file {}", out_file.display());
        libgm::save_file(&data, out_file)?;
    } else if args.in_place {
        info!("Encoding data file to same location");
        libgm::save_file(&data, path)?;
    }

    Ok(time)
}

fn disassemble_codes(code_idents: &[String], data: &GMData) -> Result<()> {
    let last_idx = code_idents.len() - 1;
    for (idx, code_ident) in code_idents.iter().enumerate() {
        let code: &Code = if let Ok(index) = code_ident.parse::<u32>() {
            let Some(gmref) = GMRef::try_from_u32(index) else { bail!("Bad code ID {index}") };
            data.codes.by_ref(gmref)?
        } else {
            data.codes.by_name(code_ident, &data.strings)?
        };
        let assembly = libgm::gml::assembly::disassemble_code(code, data)?;
        println!("===== {} =====", code.name.display(&data.strings));
        println!("{assembly}");
        if idx != last_idx {
            println!();
        }
    }
    Ok(())
}

fn main() {
    let mut args = cli::parse();
    args.tests = tests::deduplicate(args.tests);

    // If no file was specified, try to load `data.win`.
    // This is very useful for standard IDEs which run the binary with no arguments.
    if args.files.is_empty() {
        args.files = vec![PathBuf::from("data.win")];
    }

    let files: Vec<PathBuf> = match dir::get_data_files(&args.files) {
        Ok(f) => f,
        Err(e) => {
            log_error(e);
            std::process::exit(1);
        }
    };

    let mut benches: Vec<Duration> = Vec::new();
    let mut failures: usize = 0;

    let last_idx = files.len() - 1;
    for (idx, data_file_path) in files.into_iter().enumerate() {
        match handle_file(&data_file_path, &args) {
            Ok(time) => benches.push(time),
            Err(e) => {
                log_error(e);
                failures += 1;
                if args.fatal {
                    std::process::exit(2);
                }
            }
        }
        if idx < last_idx {
            println!();
        }
    }

    let count = args.files.len();
    let data_files_str =
        if count == 1 { format_args!("data file") } else { format_args!("{count} data files") };
    if args.bench && !benches.is_empty() {
        let total_time: Duration = benches.iter().sum();
        if failures > 0 {
            if count == 1 {
                info!("Loading data file took {total_time:.4?} (failed)");
            } else {
                info!("Loading {count} data files took {total_time:.4?} ({failures} failures)");
            }
        } else {
            info!("Loading {data_files_str} took {total_time:.4?}");
        }
    } else if failures > 0 {
        if count == 1 {
            info!("Loading data file failed");
        } else {
            info!("Loaded {count} data files ({failures} failed)");
        }
    } else {
        info!("Successfully loaded {data_files_str}");
    }

    if failures > 0 {
        std::process::exit(2);
    }
}

// TODO: Overhaul the CLI: Allow for viewing of relevant data, exporting assembly and more
//       Maybe move the CLI to a different repo / publish it?
