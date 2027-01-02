// SPDX-License-Identifier: GPL-3.0-only
//! Contains the `GMRef` type which is used to refer to other GameMaker elements.

use std::fmt;
use std::hash::Hash;
use std::hash::Hasher;
use std::marker::PhantomData;

use crate::elem::GMResource;
use crate::elem::string::Strings;
use crate::prelude::*;
use crate::util::fmt::typename;

// This is some bullshit to get a niche for `GMRef<T>` in -1 so that `Option<GMRef<T>>`
// is also only 4 bytes. I ran this through MIRI and it seems sound.
// TODO: replace this with `i32 is ..0x7FFF_FFFF` when pattern types are stable.
type EvilAssType = cfg_select! {
    all(
        not(any(target_arch = "avr", target_arch = "msp430")), // exclude c_int = i16
        any(
            unix,
            target_os = "hermit",
            target_os = "trusty",
            target_os = "wasi",
            // target_os = "web",
            target_os = "motor",
        )
    ) => { std::os::fd::BorrowedFd<'static> } // wraps i32
    all(target_pointer_width = "32", windows) => {
        std::os::windows::io::BorrowedSocket<'static>
    } // wraps u32
    _ => i32,
};
const _: () = assert!(size_of::<EvilAssType>() == 4, "your c_int is too probably small");

/// A reference to another GameMaker element.
///
/// This is typically a Reference by ID in the data file format,
/// but is also used for texture page items (which are pointers).
///
/// [`GMRef`] has (fake) generic types to make it clearer which type it belongs
/// to.
/// * Example without: `pub texture_mask: GMRef`
/// * Example with: `pub texture_mask: GMRef<Sprite>`
///
/// It can be resolved to the data it references using the `.resolve()` method,
/// which needs the vector the elements are stored in.
/// This means that removing or inserting elements in the middle of
/// the list will shift all their `GMRef`s; breaking them.
pub struct GMRef<T: GMResource> {
    /// The GameMaker ID / Index of this resource in the corresponding element vector.
    ///
    /// Depending on the platform, this has a niche in the all ones bitpattern (-1).
    /// That makes the size of `Option<GMRef<_>>` only 4 bytes.
    index: EvilAssType,

    /// Marker needs to be here to ignore "unused generic T" error;
    /// doesn't store any data.
    _marker: PhantomData<T>,
}

impl<T: GMResource> Copy for GMRef<T> {}
impl<T: GMResource> Clone for GMRef<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: GMResource> PartialEq for GMRef<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_i32() == other.as_i32()
    }
}
impl<T: GMResource> Eq for GMRef<T> {}

impl<T: GMResource> Hash for GMRef<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_i32().hash(state);
    }
}

impl<T: GMResource> From<GMRef<T>> for i32 {
    fn from(gm_ref: GMRef<T>) -> Self {
        gm_ref.as_i32()
    }
}

impl<T: GMResource> From<GMRef<T>> for u32 {
    fn from(gm_ref: GMRef<T>) -> Self {
        gm_ref.as_u32()
    }
}

impl<T: GMResource> From<GMRef<T>> for usize {
    fn from(gm_ref: GMRef<T>) -> Self {
        gm_ref.as_usize()
    }
}

impl<T: GMResource> fmt::Debug for GMRef<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "GMRef<{}#{}>", typename::<T>(), self.as_i32())
    }
}

impl<T: GMResource> GMRef<T> {
    #[inline]
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        // SAFETY: EvilAssType is Copy and all bitpatterns are valid for i32.
        unsafe { core::mem::transmute(self.index) }
    }

    #[inline]
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self.as_i32() as u32
    }

    #[inline]
    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.as_u32() as usize
    }

    #[inline]
    #[must_use]
    pub const fn try_from_i32(integer: i32) -> Option<Self> {
        if integer < 0 {
            return None;
        }
        // SAFETY: The only invalid bitpattern is in -1, which we just excluded.
        let index: EvilAssType = unsafe { core::mem::transmute(integer) };
        Some(Self { index, _marker: PhantomData })
    }

    #[inline]
    #[must_use]
    pub const fn try_from_u32(integer: u32) -> Option<Self> {
        Self::try_from_i32(integer as i32)
    }

    /// Converts the provided integer into a `GMRef<T>`, panicking if it is negative.
    #[inline]
    #[must_use]
    pub const fn from_i32(int: i32) -> Self {
        Self::try_from_i32(int).expect("integer is -1")
    }

    /// Converts the provided integer into a `GMRef<T>`, panicking if the highest bit is set (-1).
    #[inline]
    #[must_use]
    pub const fn from_u32(int: u32) -> Self {
        Self::try_from_u32(int).expect("integer has highest bit set")
    }

    /// Attempts to resolve this reference to an element in the given slice by its index.
    ///
    /// # Parameters
    /// - `elements`: A slice of elements indexed by `self.index`.
    ///
    /// # Errors
    /// Returns an error if `self.index` is out of bounds for the provided slice.
    #[inline]
    pub fn resolve(self, elements: &[T]) -> Result<&T> {
        let len = elements.len();
        if let Some(elem) = elements.get(self.as_usize()) {
            Ok(elem)
        } else {
            bail!("The reference {self:?} is out of bounds for elements slice with length {len}");
        }
    }

    /// Attempts to resolve this reference to an element in the given slice by its index.
    ///
    /// # Parameters
    /// - `elements`: A slice of elements indexed by `self.index`.
    ///
    /// # Errors
    /// Returns an error if `self.index` is out of bounds for the provided slice.
    #[inline]
    pub fn resolve_mut(self, elements: &mut [T]) -> Result<&mut T> {
        let len = elements.len();
        if let Some(elem) = elements.get_mut(self.as_usize()) {
            Ok(elem)
        } else {
            bail!("The reference {self:?} is out of bounds for elements slice with length {len}");
        }
    }

    /// Attempts to resolve this reference to an element in the given slice by its index.
    ///
    /// # Parameters
    /// - `elements`: A slice of nullable elements indexed by `self.index`.
    ///
    /// # Errors
    /// Returns an error if `self.index` is out of bounds for the provided slice
    /// or if the specified element is [`None`].
    #[inline]
    pub fn opt_resolve(self, elements: &[Option<T>]) -> Result<&T> {
        let len = elements.len();
        match elements.get(self.as_usize()) {
            Some(Some(elem)) => Ok(elem),
            Some(None) => {
                bail!("The reference {self:?} points to a null element (removed by asset compiler)")
            }
            None => {
                bail!(
                    "The reference {self:?} is out of bounds for elements slice with length {len}"
                );
            }
        }
    }

    /// Attempts to resolve this reference to an element in the given slice by its index.
    ///
    /// # Parameters
    /// - `elements`: A slice of nullable elements indexed by `self.index`.
    ///
    /// # Errors
    /// Returns an error if `self.index` is out of bounds for the provided slice
    /// or if the specified element is [`None`].
    #[inline]
    pub fn opt_resolve_mut(self, elements: &mut [Option<T>]) -> Result<&mut T> {
        let len = elements.len();
        match elements.get_mut(self.as_usize()) {
            Some(Some(elem)) => Ok(elem),
            Some(None) => {
                bail!("The reference {self:?} points to a null element (removed by asset compiler)")
            }
            None => {
                bail!(
                    "The reference {self:?} is out of bounds for elements slice with length {len}"
                );
            }
        }
    }
}

impl GMRef<String> {
    /// Returns a [displayable](fmt::Display) object that either debug-writes
    /// the string (using quotes) or writes something like "&lt;invalid string ref&gt;".
    #[inline]
    pub fn display(self, gm_strings: &'_ Strings) -> StringRefDisplay<'_> {
        StringRefDisplay(self.resolve(&gm_strings.elems).ok().map(String::as_str))
    }
}

/// An object that can be [displayed](fmt::Display).
///
/// This is returned by [`GMRef::<String>::display`](GMRef::display).
#[must_use = "use this struct as a format argument"]
pub struct StringRefDisplay<'a>(Option<&'a str>);

impl fmt::Display for StringRefDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            Some(string) => fmt::Debug::fmt(string, f),
            None => f.write_str("<invalid string ref>"), // not guaranteed across libgm versions
        }
    }
}
