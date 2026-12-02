// SPDX-License-Identifier: GPL-3.0-only
pub mod assembler;

use std::path::Path;

use clap::ValueEnum;
use libgm::prelude::*;
use libgm::wad::data::GMData;
use libgm::wad::load::load_bytes;
use libgm::wad::save::save_bytes;

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Test {
    All,
    Builder,
    Reparse,
    Assembler,
    NameValidation,
}

const ALL_TESTS: &[Test] = &[Test::Reparse, Test::Assembler, Test::NameValidation];

#[must_use]
pub fn deduplicate(mut tests: Vec<Test>) -> Vec<Test> {
    if tests.contains(&Test::All) {
        return ALL_TESTS.to_vec();
    }

    tests.dedup();

    if tests.contains(&Test::Reparse) {
        let writer_index = tests.iter().position(|&t| t == Test::Builder);
        if let Some(index) = writer_index {
            tests.remove(index);
        }
    }

    tests
}

pub fn perform(data: &GMData, tests: &[Test], path: &Path) -> Result<()> {
    if tests.is_empty() {
        return Ok(());
    }

    for test in tests {
        match test {
            Test::All => {
                unreachable!("Test::All is replaced by deduplication beforehand")
            }
            Test::Builder => {
                log::info!("Performing Builder Test");
                save_bytes(data)?;
            }
            Test::Reparse => {
                log::info!("Performing Reparse Test");
                if reparse(data, path)? {
                    log::warn!("Built data file's bytes differ from the original!");
                }
            }
            Test::Assembler => {
                log::info!("Performing Assembler Test");
                assembler::test(data)?;
            }
            Test::NameValidation => {
                log::info!("Performing Name Validation Test");
                data.validate_names()?;
            }
        }
    }
    Ok(())
}

fn reparse(data: &GMData, path: &Path) -> Result<bool> {
    let serialized: Vec<u8> = save_bytes(data)?;

    let meta = std::fs::metadata(path).ctx_any("fetching metadata of data file")?;
    if meta.len() != serialized.len() as u64 {
        return Ok(true);
    }

    // could be optimized
    let raw_data: Vec<u8> = std::fs::read(path).ctx_any("reading data file into memory")?;
    if serialized != raw_data {
        log::warn!("Built data file's bytes differ from the original!");
    }

    #[allow(unused)]
    let new_data = load_bytes(serialized)?;
    // crate::diff::print_diffs(data, &new_data);
    Ok(false)
}
