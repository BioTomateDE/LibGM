// SPDX-License-Identifier: GPL-3.0-only
//! A data decoding/encoding library for GameMaker data files (`data.win` / `game.unx`).
//!
//! This library provides structs and functions to
//! handle GameMaker game assets in a meaningful way.
//!
//! It provides a powerful API to the data file, which yields you full control of
//! GameMaker's internals while still providing you with abstractions to handle game assets conveniently.
//!
//! LibGM does not free you from all redundancies found in the data file format.
//! It does not aim to restore a data file into a classic GameMaker project structure.
//! This tradeoff makes loading and savig data files faster, allows you to view and edit slightly malformed
//! data files, and stays as close to the original data file layout when serializing.
//! Perhaps there can be a high-level crate in the future that abstracts on this library.
//!
//! ## Usage
//! For most purposes, using the [`load_file`] and [`save_file`] functions is enough.
//! If you need more control, you can use [`load_bytes`], [`save_bytes`] or [`LoadingOptions`].
//!
//! It is recommended to import the prelude so important types and traits are available to use:
//! ```
//! use libgm::prelude::*;
//! ```
//!
//! This is an example of how to open a data file stored on disk
//! and extract some basic information:
//! ```no_run
//! # fn main() -> libgm::Result<()> {
//! use libgm::prelude::*;
//!
//! let path = "C:/Program Files (x86)/Steam/steamapps/common/Undertale/data.win";
//! let data: GMData = libgm::load_file(path)?;
//!
//! let name: &str = data.strings.by_ref(data.general_info.display_name)?;
//! let width = data.general_info.window_width;
//! let height = data.general_info.window_height;
//! println!("Opened {name}!");
//! println!("Game window size is {width}x{height} pixels.");
//! println!("This data file has {} sprites.", data.sprites.len());
//! # Ok(()) }
//! ```
//!
//! Modifiying parts of the game:
//! ```no_run
//! # fn main() -> libgm::Result<()> {
//! use libgm::elem::game_object::GameObject;
//! use libgm::elem::sprite::Sprite;
//! use libgm::prelude::*;
//!
//! let mut data: GMData = libgm::load_file("game.unx")?;
//! let object: &mut GameObject = data.game_objects.by_name_mut("obj_mysteryman", &data.strings)?;
//! object.solid = true;
//! object.depth = 66666;
//!
//! let sprite: &Sprite = data.sprites.by_opt_ref(object.sprite)?;
//! let w: u32 = sprite.width;
//! let h: u32 = sprite.width;
//! println!("Mysteryman's sprite dimensions are {w}x{h} pixels");
//!
//! libgm::save_file(&data, "game_modded.unx")?;
//! # Ok(()) }
//! ```
//!
//! More complicated deserialization for data files stored in memory:
//! ```no_run
//! # fn some_sophisticated_source() -> &'static [u8] { &[] }
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use libgm::elem::audio::Audio;
//! use libgm::elem::sound::SoundFlags;
//! use libgm::prelude::*;
//! use libgm::wad::load::LoadingOptions;
//!
//! let bytes: &[u8] = some_sophisticated_source();
//! let mut loader = LoadingOptions::default().strict(true);
//! let data: GMData = loader.load_bytes(bytes)?;
//! std::fs::create_dir_all("exported_sounds")?;
//!
//! for sound in data.sounds.elements() {
//!     if !sound.flags.contains(SoundFlags::EMBEDDED) {
//!         continue;
//!     }
//!     sound.validate_name(&data.strings)?;
//!     let name = data.strings.by_ref(sound.name)?;
//!     let audio: &Audio = data.audios.by_opt_ref(sound.audio)?;
//!     let path = format!("exported_sounds/{name}.wav");
//!     std::fs::write(path, &*audio.data)?;
//! }
//! # Ok(()) }
//! ```
//!
//! For more information on the GameMaker specifics, check out the [`wad`] module.
//!
//! ## Disclaimer
//! This library is mainly tested against different Undertale and Deltarune versions.
//! Other games may encounter some issues.
//! Please report them to the attached Codeberg repository.
//!
//! LibGM is designed to roundtrip: Loading a data file and then saving it
//! without any modifications should produce the same exact output file.
//! If this assertion fails for some game, you can report this issue as well.
//!
//! If you have any questions or concerns about my code
//! or documentation, please contact me via either:
//! - Discord DM: `@biotomate.de`
//! - [Codeberg Issue](https://codeberg.org/BioTomateDE/LibGM/issues/new)
//! - [GitHub Issue](https://github.com/BioTomateDE/LibGM/issues/new)
//! - [Email](mailto:rust@biotomate.dev?Subject=LibGM%20Question)
//!
//! ## Panicking
//! This library *should* never panic.
//! All malformed data files are caught into LibGM's custom error type.
// This isn't true lol, version detection is full of potential int overflows.
//! However, since this library is not entirely mature yet, there might still be a few
//! bugs. For GUI applications, I would definitely recommend to enable the
//! `catch-panic` crate feature (which is enabled by default anyway).
//!
//! ## Missing features
//! The following features are not yet supported by LibGM:
//! - Special Vector Sprites
//! - Only partial pre WAD version 15 support (pre 2016)
//! - Only partial/untested big endian support
//!
//! ## Breaking changes
//! Some things in this library are **not** considered "breaking changes" and
//! may be modified in SemVer patch updates. These could bring unwanted change
//! of behavior to your program if you have your `Cargo.lock` gitignored.
//! This applies to log messages; including timing, code origin location and the actual message string.
//! It also applies to contents of an error, i.e. the message
//! string and the context chain (strings and lengths).
//! So yeah, don't try to extract stuff from logs or error messages.
//! Also stuff marked as `#[doc(hidden)]` is to be considered internal.
//!
//! If you come across an item with docs saying "this may change in the future",
//! then don't worry; those changes will still require a SemVer minor increment.
//!
//! ## Credits
//! This project is effectively a Rust port of
//! [UndertaleModTool](https://github.com/UnderminersTeam/UndertaleModTool).
//! Version detection code, some element docstrings and other parts are taken from there.
//! Huge shoutout to the Underminers Team!
//!
//! [`LoadingOptions`]: crate::wad::load::LoadingOptions

const _: () = assert!(
    size_of::<usize>() >= size_of::<u32>(),
    "Cannot safely convert from u32 to usize on this platform. \
     Since GameMaker data files are 32-bit, this library will not function properly."
);

// Private modules
mod util;

// Public modules
pub mod actions;
pub mod elem; // this one's important
pub mod error;
pub mod gm_enum;
pub mod gml;
pub mod log;
pub mod prelude;
pub mod upgrade;
pub mod wad; // this one's also important

// This thing
#[cfg(doc)]
#[doc = include_str!("../../SPEC.md")]
pub mod __spec {}

// Convenience re-exports
pub use crate::error::Error;
pub use crate::error::Result;
pub use crate::wad::load::load_bytes;
pub use crate::wad::load::load_file;
pub use crate::wad::save::save_bytes;
pub use crate::wad::save::save_file;

// Unstable rust features that the library could benefit from:
// * Reflection -- `type_info` @ https://github.com/rust-lang/rust/issues/146922
//   -> Better `typename` util: sensibly shorten paths, even in generics, at compile time
// * Custom niches -- `pattern_types` @ https://github.com/rust-lang/rust/issues/123646
//   -> Clean up the `GMRef` niche hack; also constrain it further that the high bit is never set
// * Macros 2.0 -- `decl_macro` @ https://github.com/rust-lang/rust/issues/39412
//   -> Proper macro paths; stop exporting at crate root
//   -> No need to re-export macros within the crate
//   -> Migrate `macro_rules!` to `macro`; slightly nicer syntax
// * Proper trait sealing -- `impl_restriction` @ https://github.com/rust-lang/rust/issues/105077
//   -> Get rid of `trait Sealed {}` stuff and replace it with `pub trait impl(crate) ...`
// * Const traits -- too many feature gates
//   -> can more functions const, perhaps turn some stuff into constants
//   -> can replace `matches!` with `==` in const fns
// * Const block items -- `const_block_items` @ https://github.com/rust-lang/rust/issues/149226
//   -> Replace `const _: () = assert!(...);` with `const { assert!(...) }`
