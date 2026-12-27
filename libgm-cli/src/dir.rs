// SPDX-License-Identifier: GPL-3.0-only
use std::fs::ReadDir;
use std::fs::{self};
use std::path::Path;
use std::path::PathBuf;

use libgm::prelude::*;

/// Fetch all contained GameMaker data files within a directory.
///
/// This operation is NOT recursive and will only search for files directly
/// within the directory (no subdirectories!).
///
/// Only files with a `.win`, `.unx`, `.ios` or `.droid` extension are
/// considered GameMaker data files. Other files will be skipped.
fn list_dir(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut data_file_paths: Vec<PathBuf> = Vec::new();
    let dir: ReadDir = fs::read_dir(dir).ctx_any("reading data file folder")?;

    for entry in dir {
        let entry = entry.ctx_any("reading directory entry metadata")?;

        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension() else {
            continue;
        };

        let Some(ext) = ext.to_str() else {
            bail!("Invalid UTF-8 file extension {}", ext.display())
        };

        if matches!(ext, "win" | "unx" | "ios" | "droid") {
            data_file_paths.push(path);
        }
    }

    Ok(data_file_paths)
}

pub fn get_data_files(input_files: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();

    for path in input_files {
        let metadata =
            fs::metadata(path).ctx_any(|| format!("reading metadata of {}", path.display()))?;

        if metadata.is_dir() {
            let dir_files: Vec<PathBuf> = list_dir(path)
                .ctx(|| format!("reading entries of directory {:?}", path.display()))?;
            files.extend(dir_files);
        } else {
            files.push(path.clone());
        }
    }

    files.sort();
    Ok(files)
}
