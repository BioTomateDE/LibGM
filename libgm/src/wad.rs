// SPDX-License-Identifier: GPL-3.0-only
//! Everything related to (de)serialization of GameMaker data files.

mod memory;
mod reference;
mod version_detection;

pub mod chunk;
pub mod data;
pub mod load; // this one's important
pub mod save; // also important
pub mod version;

use std::any::type_name;
use std::fmt;
use std::ops::Deref;
use std::ops::DerefMut;

pub use self::data::GMData;
pub use self::load::load_bytes;
pub use self::load::load_file;
pub use self::reference::GMRef;
pub use self::save::save_bytes;
pub use self::save::save_file;
pub use self::version::GMVersion;

/// A wrapper struct that holds a vector, slice or array.
///
/// This allows for Debug derives but does not print out the entire data as numbers.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Blob<T: BlobLike>(pub T);

impl<T: BlobLike> fmt::Debug for Blob<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.debugfmt(f)
    }
}

impl<T: BlobLike> Deref for Blob<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: BlobLike> DerefMut for Blob<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// A vector, slice or array; usually of `u8`.
pub trait BlobLike: private::Sealed {
    /// Not part of the public API.
    #[doc(hidden)]
    fn debugfmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl<T: Copy> private::Sealed for Vec<T> {}
impl<T: Copy> BlobLike for Vec<T> {
    fn debugfmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Vec<{}> ({} elems)", type_name::<T>(), self.len())
    }
}

impl<T: Copy> private::Sealed for &[T] {}
impl<T: Copy> BlobLike for &[T] {
    fn debugfmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}] ({} elems)", type_name::<T>(), self.len())
    }
}

impl<T: Copy, const N: usize> private::Sealed for [T; N] {}
impl<T: Copy, const N: usize> BlobLike for [T; N] {
    fn debugfmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}; {}]", type_name::<T>(), N)
    }
}

mod private {
    pub trait Sealed {}
}
