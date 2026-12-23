// SPDX-License-Identifier: GPL-3.0-only
use std::path::PathBuf;

use clap::Parser;

use crate::actions::Action;
use crate::tests::Test;

/// A simple CLI for operating and debugging LibGM
#[derive(Parser, Debug)]
pub struct Args {
    /// The GameMaker data file(s) to load.
    ///
    /// Default: `./data.win`
    pub files: Vec<PathBuf>,

    /// The path of the output data file to serialize.
    ///
    /// Leaving this empty will skip rebuilding.
    #[arg(short, long)]
    pub out: Option<PathBuf>,

    /// If true, will serialize to the same file again.
    #[arg(long)]
    pub in_place: bool,

    /// Whether to abort if there are errors while handling a data file.
    #[arg(long)]
    pub fatal: bool,

    /// Whether to allow invalid constants / alignment while deserializing.
    ///
    /// Default: false
    #[arg(long)]
    pub lenient: bool,

    /// Display info about the data file.
    ///
    /// Default: false
    #[arg(short, long)]
    pub info: bool,

    /// The tests to execute.
    #[arg(short, long, value_delimiter = ',')]
    pub tests: Vec<Test>,

    /// Actions to perform on the data file.
    #[arg(short, long, value_delimiter = ',')]
    pub actions: Vec<Action>,

    /// Code entries to disassemble.
    #[arg(short, long, value_delimiter = ',')]
    pub codes: Vec<String>,

    /// Data files to compare to.
    #[arg(short, long, value_delimiter = ',')]
    pub diffs: Vec<PathBuf>,

    /// Whether to primitively benchmark the load times.
    #[arg(long)]
    pub bench: bool,

    /// Whether to dump all sprites.
    #[arg(long)]
    pub dump_sprites: bool,

    /// Whether to dump all texture pages.
    #[arg(long)]
    pub dump_texture_pages: bool,
}

#[must_use]
pub fn parse() -> Args {
    let args = Args::parse();
    if args.out.is_some() && args.files.len() > 1 {
        bail("cannot use --out with multiple input files");
    }
    args
}

fn bail(msg: impl std::fmt::Display) -> ! {
    clap::Error::raw(clap::error::ErrorKind::ValueValidation, msg).exit()
}
