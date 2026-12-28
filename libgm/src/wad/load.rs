// SPDX-License-Identifier: GPL-3.0-only
//! Functions and writer structs related to deserializing GameMaker data files.
//!
//! Some of these functions are also re-exported at the crate root.

pub(crate) mod chunk;
pub mod integrity;
mod lists;
mod numbers;
pub(crate) mod reader;
pub(super) mod resources;

use std::fmt;
use std::panic::AssertUnwindSafe;
use std::panic::RefUnwindSafe;
use std::path::Path;

use crate::elem::animation_curve::AnimationCurves;
use crate::elem::audio::Audios;
use crate::elem::audio_group::AudioGroups;
use crate::elem::code::Codes;
use crate::elem::code::check_yyc;
use crate::elem::data_file::DataFiles;
use crate::elem::embedded_image::EmbeddedImages;
use crate::elem::extension::Extensions;
use crate::elem::feature_flag::FeatureFlags;
use crate::elem::filter_effect::FilterEffects;
use crate::elem::font::Fonts;
use crate::elem::function::Functions;
use crate::elem::game_end::GameEndScripts;
use crate::elem::game_object::GameObjects;
use crate::elem::general_info::GeneralInfo;
use crate::elem::global_init::GlobalInitScripts;
use crate::elem::language::LanguageInfo;
use crate::elem::options::Options;
use crate::elem::particle_emitter::ParticleEmitters;
use crate::elem::particle_system::ParticleSystems;
use crate::elem::path::Paths;
use crate::elem::room::Rooms;
use crate::elem::script::Scripts;
use crate::elem::sequence::Sequences;
use crate::elem::shader::Shaders;
use crate::elem::sound::Sounds;
use crate::elem::sprite::Sprites;
use crate::elem::string::Strings;
use crate::elem::tag::Tags;
use crate::elem::texture_group_info::TextureGroupInfos;
use crate::elem::texture_page::TexturePages;
use crate::elem::texture_page_item::TexturePageItems;
use crate::elem::tileset::Tilesets;
use crate::elem::timeline::Timelines;
use crate::elem::ui_node::UINodes;
use crate::elem::variable::Variables;
use crate::log;
use crate::prelude::*;
use crate::util::bench::Stopwatch;
use crate::util::unwind::catch;
use crate::wad::chunk::ChunkName;
use crate::wad::data::Endianness;
use crate::wad::data::GMData;
use crate::wad::data::Metadata;
use crate::wad::load::chunk::ChunkBounds;
use crate::wad::load::reader::DataReader;
use crate::wad::version_detection::detect_format_version;

const ERR_MASSIVE: &str = "Data file size exceeds the signed 32-bit integer limit which will lead \
                           to bugs in LibGM and the runner";

pub struct LoadingOptions {
    /// Validates that known constant values in the data format
    /// match their expected values (e.g., reserved fields that should be zero
    /// or deprecated values that are always the same for compatibility).
    /// Also verifies that all pointer offsets and data structures
    /// are properly aligned according to their type requirements.
    ///
    /// This provides additional validation against data corruption or version mismatches.
    ///
    /// Only disable this option if you want to load a half-broken data file
    /// (or non-officially generated data file) and keep in mind that it might
    /// produce a garbage [`GMData`].
    pub strict: bool,

    /// A logger function/closure.
    pub logger: log::Logger,
}

impl Default for LoadingOptions {
    fn default() -> Self {
        Self { strict: true, logger: Box::new(log::default_logger) }
    }
}

impl fmt::Debug for LoadingOptions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("LoadingOptions").field("strict", &self.strict).finish_non_exhaustive()
    }
}

impl LoadingOptions {
    /// Creates loading options with `strict = true` and a default logger.
    #[must_use]
    pub fn new_strict() -> Self {
        Self { strict: true, ..Default::default() }
    }

    /// Creates loading options with `strict = false` and a default logger.
    ///
    /// You should usually choose the strict option, otherwise you may end up
    /// with broken [`GMData`].
    #[must_use]
    pub fn new_lenient() -> Self {
        Self { strict: false, ..Default::default() }
    }

    /// Replaces `self.logger` and returns the modified loading options.
    #[must_use]
    pub fn with_logger(
        mut self,
        logger: impl FnMut(Error, log::LogLevel) + RefUnwindSafe + 'static,
    ) -> Self {
        self.logger = Box::new(logger);
        self
    }

    /// Replaces `self.logger` and returns the modified loading options.
    #[must_use]
    pub fn with_boxed_logger(mut self, logger: log::Logger) -> Self {
        self.logger = logger;
        self
    }

    /// Deserializes a GameMaker data file (stored in memory) with the specified options.
    ///
    /// If you want to deserialize a data file stored on disk, check out [`LoadingOptions::load_file`].
    ///
    /// For more information on the data file format, see [`crate::wad`].
    pub fn load_bytes(&mut self, bytes: impl AsRef<[u8]>) -> Result<GMData> {
        let bytes = bytes.as_ref();
        deserialize(bytes, self).ctx("loading GameMaker data from bytes")
    }

    #[deprecated(since = "0.8.0", note = "renamed to load_bytes")]
    pub fn parse_bytes(&mut self, bytes: impl AsRef<[u8]>) -> Result<GMData> {
        self.load_bytes(bytes)
    }

    /// Deseerializes a GameMaker data file (stored on disk) with the specified options.
    ///
    /// If you want to deserialize a data file stored in memory, check out [`LoadingOptions::load_bytes`].
    ///
    /// For more information on the data file format, see [`crate::wad`].
    pub fn load_file(&mut self, data_file_path: impl AsRef<Path>) -> Result<GMData> {
        let path = data_file_path.as_ref();
        let result = cfg_select! {
            feature = "mmap" => deserialize(&mmap(path, "data")?, self),
            _ => deserialize(&read_file(path, "data")?, self),
        };
        let mut gm_data: GMData =
            result.ctx(|| format!("deserializing GameMaker data file `{}`", path.display()))?;
        gm_data.meta.location = Some(path.to_path_buf());
        Ok(gm_data)
    }

    #[deprecated(since = "0.8.0", note = "renamed to load_file")]
    pub fn parse_file(&mut self, data_file_path: impl AsRef<Path>) -> Result<GMData> {
        self.load_file(data_file_path)
    }

    /// Deserializes a GameMaker audio group file with the specified options.
    ///
    /// If the `mmap` crate feature is enabled, then memory-mapping will be used
    /// instead of copying the entire file into memory.
    pub fn load_audiogroup_file(&mut self, path: impl AsRef<Path>) -> Result<Audios> {
        let path: &Path = path.as_ref();
        cfg_select! {
            feature = "mmap" => self.load_audiogroup_bytes(&mmap(path, "audio group")?),
            _ => self.load_audiogroup_bytes(&read_file(path, "audio group")?),
        }
    }

    /// Deserializes a GameMaker audio group file (stored in memory) with the specified options.
    pub fn load_audiogroup_bytes(&mut self, bytes: impl AsRef<[u8]>) -> Result<Audios> {
        let mut reader: DataReader = read_form(bytes.as_ref(), self)?;
        reader.read_chunk()
    }
}

/// Deserializes a GameMaker data file (stored in memory) with default options.
///
/// If you want to customize deserialization options, check out [`LoadingOptions`].
/// If you want to load a data file stored on disk, check out [`load_file`].
///
/// For more information on the data file format, see [`crate::wad`].
pub fn load_bytes(bytes: impl AsRef<[u8]>) -> Result<GMData> {
    LoadingOptions::default().load_bytes(bytes)
}

#[deprecated(since = "0.8.0", note = "renamed to load_bytes")]
pub fn parse_bytes(bytes: impl AsRef<[u8]>) -> Result<GMData> {
    load_bytes(bytes)
}

/// Deserializes a GameMaker data file (stored on disk) with default options.
///
/// If you want to customize deserialization options or load a data file
/// stored in memory, check out [`LoadingOptions::load_bytes`].
pub fn load_file(data_file_path: impl AsRef<Path>) -> Result<GMData> {
    LoadingOptions::default().load_file(data_file_path)
}

#[deprecated(since = "0.8.0", note = "renamed to load_file")]
pub fn parse_file(data_file_path: impl AsRef<Path>) -> Result<GMData> {
    load_file(data_file_path)
}

/// Deserializes a GameMaker audio group file (stored on disk) with default options.
///
/// If you want to customize deserialization options, check out [`LoadingOptions::load_audiogroup_file`].
pub fn load_audiogroup_file(path: impl AsRef<Path>) -> Result<Audios> {
    let path = path.as_ref();
    let _stopwatch = Stopwatch::start();
    let bytes: Vec<u8> =
        std::fs::read(path).ctx_any(|| format!("reading audio group file {}", path.display()))?;
    log::trace!("Reading audio group file bytes took {_stopwatch}");
    LoadingOptions::default().load_audiogroup_bytes(bytes)
}

/// Deserializes a GameMaker audio group file (stored in memory) with default options.
///
/// If you want to customize deserialization options, check out [`LoadingOptions::load_audiogroup_bytes`].
pub fn load_audiogroup_bytes(bytes: impl AsRef<[u8]>) -> Result<Audios> {
    LoadingOptions::default().load_audiogroup_bytes(bytes)
}

// Utility
#[cfg(not(feature = "mmap"))]
fn read_file(path: &Path, kind: &'static str) -> Result<Vec<u8>> {
    let meta: std::fs::Metadata = std::fs::metadata(path)
        .ctx_any(|| format!("fetching metadata of {kind} file `{}`", path.display()))?;
    if meta.len() >= i32::MAX as u64 {
        bail!("{ERR_MASSIVE}");
    }
    let _stopwatch = Stopwatch::start();
    let bytes: Vec<u8> =
        std::fs::read(path).ctx_any(|| format!("reading {kind} file `{}`", path.display()))?;
    log::trace!("Loading {kind} file bytes into memory took {_stopwatch}");
    Ok(bytes)
}

#[cfg(feature = "mmap")]
fn mmap(path: &Path, kind: &'static str) -> Result<memmap2::Mmap> {
    use std::fs::File;

    let options = &mut File::options();
    options.read(true);
    #[cfg(windows)]
    {
        // Properly locks the file; cannot be modified or deleted by other processes.
        // https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea#:~:text=FILE%5FSHARE%5FREAD
        std::os::windows::fs::OpenOptionsExt::share_mode(options, 1);
    }
    let file =
        options.open(path).ctx_any(|| format!("opening {kind} file `{}`", path.display()))?;
    let meta: std::fs::Metadata = file
        .metadata()
        .ctx_any(|| format!("fetching metadata of {kind} file `{}`", path.display()))?;
    if meta.len() >= i32::MAX as u64 {
        bail!("{ERR_MASSIVE}");
    }

    // No need to lock again on Windows.
    #[cfg(not(windows))]
    {
        // Only advisory! This basically does nothing, unless the other processes explicitly check it.
        file.try_lock().ctx_any("locking file")?;
    }

    // SAFETY: no not really
    unsafe { ::memmap2::Mmap::map(&file) }.ctx_any("memory-mapping data file")

    // TODO: should we use the `populate` option to prefault the pages? benchmarks welcome
}

// ================ Actual logic here =================
fn read_form<'data, 'opts>(
    bytes: &'data [u8],
    options: &'opts mut LoadingOptions,
) -> Result<DataReader<'data, 'opts>> {
    let root = bytes.get(0..4);
    let endianness = match root {
        Some(b"FORM") => Endianness::Little,
        Some(b"MROF") => Endianness::Big,
        _ => bail!("This is not a GameMaker data file"),
    };

    // Length assertion
    if bytes.len() >= i32::MAX as usize {
        bail!("{ERR_MASSIVE}");
    }

    let mut reader = DataReader::new(bytes, options);
    reader.endianness = endianness;
    reader.cur_pos = 4;

    if endianness == Endianness::Big {
        reader.warn("Big endian format might not work, proceed with caution");
    }

    // Length assertion
    let remaining_data_len = reader.read_u32().ctx("reading total data length")?;
    let total_data_len = remaining_data_len + 8; // 8 = reader.cur_pos
    if total_data_len as usize != bytes.len() {
        bail!(
            "Specified FORM data length is {} but data is actually {} bytes long",
            total_data_len,
            bytes.len(),
        );
    }

    // Read chunks into HashMap (FORM)
    while reader.cur_pos + 8 < total_data_len {
        let mut known = true;

        let mut bytes: [u8; 4] = *reader.read_bytes_const()?;
        if reader.endianness == Endianness::Big {
            bytes.reverse();
        }
        let name = match ChunkName::from_bytes(bytes) {
            Ok(c) => c,
            Err(e) if reader.options.strict => return Err(e),
            Err(e) => {
                reader.warn(e);
                known = false;
                ChunkName::DAFL //stub
            }
        };

        let chunk_length = reader.read_u32()?;
        let start_pos = reader.cur_pos;

        // Skip `chunk_length` bytes; moving to the end of the chunk.
        // Additional checks for integer overflows.
        reader.cur_pos = reader
            .cur_pos
            .checked_add(chunk_length)
            .filter(|&pos| pos <= total_data_len)
            .ok_or_else(|| {
                format!(
                    "Chunk {name} out of bounds: specified length {chunk_length} would exceed \
                     total length {total_data_len}"
                )
            })?;

        let end_pos = reader.cur_pos;
        reader.last_chunk = name;

        if known {
            let chunk_bounds = ChunkBounds { start_pos, end_pos };
            reader.chunks.push(name, chunk_bounds)?;
            reader.chunk_order.push(name);
        }
    }

    Ok(reader)
}

fn read_bytecode_chunks(reader: &mut DataReader) -> Result<(Codes, Functions, Variables)> {
    let is_yyc: bool = match check_yyc(reader) {
        Ok(yyc) => yyc,
        Err(e) if reader.options.strict => return Err(e).ctx("Checking YYC"),
        Err(e) => {
            reader.warn(e.ctx("YYC integrity check failed"));
            false
        }
    };

    if is_yyc {
        reader.warn("YYC is untested, issues may occur");
        Ok((Codes::default(), Functions::default(), Variables::default()))
    } else {
        let variables = reader.read_chunk()?; // Sets `reader.variable_occurrences`
        let functions = reader.read_chunk()?; // Sets `reader.function_occurrences`
        let codes = reader.read_chunk()?;
        Ok((codes, functions, variables))
    }
}

#[inline]
fn deserialize(bytes: &[u8], options: &mut LoadingOptions) -> Result<GMData> {
    let options = AssertUnwindSafe(options); // never inspected after catching a panic
    catch(|| deserialize_impl(bytes, options))
}

#[allow(clippy::too_many_lines)]
fn deserialize_impl(
    bytes: &[u8],
    options: AssertUnwindSafe<&mut LoadingOptions>,
) -> Result<GMData> {
    let AssertUnwindSafe(options) = options;
    let _stopwatch = Stopwatch::start();
    let mut reader: DataReader = read_form(bytes, options).ctx("deserializing FORM")?;

    if !reader.chunks.contains(ChunkName::STRG) {
        bail!("Chunk STRG does not exist");
    }
    if !reader.chunks.contains(ChunkName::GEN8) {
        bail!("Chunk GEN8 does not exist");
    }
    if !reader.chunks.contains(ChunkName::OPTN) {
        bail!("Chunk OPTN does not exist");
    }

    // Set the STRG chunk so that the reader can force-read strings.
    reader.string_chunk = reader.chunks.get(ChunkName::STRG).ok_or("Chunk STRG does not exist")?;

    let _stopwatch2 = Stopwatch::start();
    reader.version = detect_format_version(&mut reader).ctx("detecting format version")?;
    log::debug!("Detecting format version took {:.2?}", _stopwatch2.elapsed());

    // The following chunk read order is required:
    // Required: STRG --> most others
    // Then (in any order):
    // * [FUNC, VARI] --> CODE
    // * TPAG --> [BGND, EMBI, FONT, OPTN, SPRT]

    let strings: Strings = reader.read_chunk()?;
    let texture_page_items: TexturePageItems = reader.read_chunk()?;

    let codes: Codes;
    let functions: Functions;
    let variables: Variables;
    (codes, functions, variables) = read_bytecode_chunks(&mut reader)?;

    // Read all other chunks. This is allowed to be executed arbitrary order.
    let _stopwatch2 = Stopwatch::start();

    let texture_pages: TexturePages = reader.read_chunk()?;
    let scripts: Scripts = reader.read_chunk()?;
    let fonts: Fonts = reader.read_chunk()?;
    let sprites: Sprites = reader.read_chunk()?;
    let game_objects: GameObjects = reader.read_chunk()?;
    let general_info: GeneralInfo = reader.read_chunk()?;
    let rooms: Rooms = reader.read_chunk()?;
    let tilesets: Tilesets = reader.read_chunk()?;
    let audios: Audios = reader.read_chunk()?;
    let sounds: Sounds = reader.read_chunk()?;
    let paths: Paths = reader.read_chunk()?;
    let options: Options = reader.read_chunk()?;
    let sequences: Sequences = reader.read_chunk()?;
    let particle_systems: ParticleSystems = reader.read_chunk()?;
    let particle_emitters: ParticleEmitters = reader.read_chunk()?;
    let language_info: LanguageInfo = reader.read_chunk()?;
    let extensions: Extensions = reader.read_chunk()?;
    let audio_groups: AudioGroups = reader.read_chunk()?;
    let global_init_scripts: GlobalInitScripts = reader.read_chunk()?;
    let game_end_scripts: GameEndScripts = reader.read_chunk()?;
    let shaders: Shaders = reader.read_chunk()?;
    let ui_nodes: UINodes = reader.read_chunk()?;
    let timelines: Timelines = reader.read_chunk()?;
    let embedded_images: EmbeddedImages = reader.read_chunk()?;
    let texture_group_infos: TextureGroupInfos = reader.read_chunk()?;
    let tags: Tags = reader.read_chunk()?;
    let feature_flags: FeatureFlags = reader.read_chunk()?;
    let filter_effects: FilterEffects = reader.read_chunk()?;
    let animation_curves: AnimationCurves = reader.read_chunk()?;
    reader.read_chunk::<DataFiles>()?;

    log::trace!("Reading independent chunks took {_stopwatch2}");

    let meta = Metadata {
        version: reader.version,
        location: None,
        chunk_padding: reader.chunk_padding,
        endianness: reader.endianness,
        original_data_size: reader.size(),
        chunks: reader.chunk_order,
    };

    let data = GMData {
        meta,
        animation_curves,
        audio_groups,
        audios,
        codes,
        embedded_images,
        extensions,
        feature_flags,
        filter_effects,
        fonts,
        functions,
        game_end_scripts,
        game_objects,
        general_info,
        global_init_scripts,
        language_info,
        options,
        particle_emitters,
        particle_systems,
        paths,
        rooms,
        ui_nodes,
        scripts,
        sequences,
        shaders,
        sounds,
        sprites,
        strings,
        tags,
        texture_group_infos,
        texture_page_items,
        texture_pages,
        tilesets,
        timelines,
        variables,
    };

    log::trace!("Loading data took {_stopwatch}");
    Ok(data)
}
