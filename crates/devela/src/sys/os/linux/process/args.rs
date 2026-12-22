//
//! Defines [`LinuxArgs`].
//

use crate::{CStr, LinuxError, LinuxResult, PhantomData, c_char, is};

const FULL: LinuxError = LinuxError::Other("too many arguments");

#[doc = crate::_tags!(linux runtime)]
/// The arguments or the environment of a new program, without allocation.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/process", struct LinuxArgs),
}]
///
/// It holds up to `CAP` borrowed strings, as the null-terminated array of pointers
/// that `execve` expects.
///
/// # Examples
/// ```
/// use devela::LinuxArgs;
///
/// let args = LinuxArgs::<4>::from_slice(&[c"sh", c"-c", c"exit 3"])?;
/// assert_eq![args.len(), 3];
///
/// // The contents of `/proc/self/environ`, with a variable replaced.
/// let mut env = LinuxArgs::<64>::new();
/// env.push_block(b"HOME=/root\0TERM=linux\0")?;
/// env.set_var(c"TERM=xterm-256color")?;
/// assert![env.iter().eq([c"HOME=/root", c"TERM=xterm-256color"])];
/// # Ok::<(), devela::LinuxError>(())
/// ```
#[must_use]
#[derive(Clone, Debug)]
#[repr(C)] // `end` must follow `ptrs`
pub struct LinuxArgs<'a, const CAP: usize> {
    // Every pointer from `len` on is null.
    ptrs: [*const c_char; CAP],
    end: *const c_char,
    len: usize,
    _strings: PhantomData<&'a CStr>,
}

impl<const CAP: usize> Default for LinuxArgs<'_, CAP> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const CAP: usize> LinuxArgs<'a, CAP> {
    /// Returns an empty list.
    pub const fn new() -> Self {
        let null = ::core::ptr::null();
        Self {
            ptrs: [null; CAP],
            end: null,
            len: 0,
            _strings: PhantomData,
        }
    }
    /// Returns a list with the given strings.
    ///
    /// # Errors
    /// Returns an error if there are more than `CAP`.
    pub fn from_slice(strings: &[&'a CStr]) -> LinuxResult<Self> {
        let mut new = Self::new();
        for s in strings {
            new.push(s)?;
        }
        Ok(new)
    }

    /// Returns a list with as many of the given strings as fit.
    ///
    /// Compare their lengths to know whether any was left out. Leaving out arguments
    /// can change what a program does, so it's rarely safe for more than optional ones.
    pub fn from_slice_truncate(strings: &[&'a CStr]) -> Self {
        let mut new = Self::new();
        for s in strings.iter().take(CAP) {
            let _ = new.push(s);
        }
        new
    }

    /// Returns the number of strings.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }
    /// Returns whether there are no strings.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// Returns an iterator over the strings.
    pub fn iter(&self) -> impl Iterator<Item = &'a CStr> {
        // SAFETY: the first `len` pointers come from strings that live for 'a.
        self.ptrs[..self.len].iter().map(|p| unsafe { CStr::from_ptr(*p) })
    }
    /// Returns the null-terminated array of pointers.
    #[must_use]
    pub const fn as_ptr(&self) -> *const *const c_char {
        // The pointer covers the whole struct, so it can also read `end`.
        (self as *const Self).cast()
    }

    /// Appends a string.
    ///
    /// # Errors
    /// Returns an error if the list is full.
    pub fn push(&mut self, string: &'a CStr) -> LinuxResult<()> {
        *self.ptrs.get_mut(self.len).ok_or(FULL)? = string.as_ptr();
        self.len += 1;
        Ok(())
    }
    /// Appends every string of a block where each one ends with a NUL,
    /// like the contents of `/proc/self/environ`.
    ///
    /// # Errors
    /// Returns an error if the list gets full or the last string has no NUL.
    /// The strings before it are kept.
    pub fn push_block(&mut self, mut block: &'a [u8]) -> LinuxResult<()> {
        while !block.is_empty() {
            let string = CStr::from_bytes_until_nul(block)
                .map_err(|_| LinuxError::Other("unterminated string"))?;
            self.push(string)?;
            block = &block[string.count_bytes() + 1..];
        }
        Ok(())
    }
    /// Appends as many strings of a block as fit, and returns how many were left out.
    ///
    /// Strings are never cut. A last one without a NUL is left out, so the block can come
    /// from a file that didn't fit in its buffer.
    ///
    /// See also [`push_block`][Self::push_block].
    pub fn push_block_truncate(&mut self, block: &'a [u8]) -> usize {
        let mut left_out = 0;
        for bytes in block.split_inclusive(|b| *b == 0) {
            match CStr::from_bytes_with_nul(bytes) {
                Ok(string) if self.push(string).is_ok() => {}
                _ => left_out += 1,
            }
        }
        left_out
    }
    /// Sets an environment variable in this list, given as `NAME=value`.
    ///
    /// Replaces the first one with the same name, or else appends it.
    ///
    /// Unlike [`std::env::set_var`], it doesn't change the environment of this process,
    /// which other threads could be reading, so it's safe.
    ///
    /// [`std::env::set_var`]: https://doc.rust-lang.org/std/env/fn.set_var.html
    ///
    /// # Errors
    /// Returns an error if it has no name, or if the list is full.
    pub fn set_var(&mut self, var: &'a CStr) -> LinuxResult<()> {
        let bytes = var.to_bytes();
        let name_len = bytes.iter().position(|b| *b == b'=').unwrap_or(0);
        is! { name_len == 0, return Err(LinuxError::Other("invalid variable name")) }
        let name = &bytes[..=name_len];
        let found = self.iter().position(|v| v.to_bytes().starts_with(name));
        match found {
            Some(i) => {
                self.ptrs[i] = var.as_ptr();
                Ok(())
            }
            None => self.push(var),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LinuxArgs;

    #[test]
    fn linux_args() {
        let mut a = LinuxArgs::<2>::new();
        assert![a.is_empty()];
        a.push_block(b"A=1\0AB=2\0").unwrap();
        assert![a.push(c"C").is_err()];
        a.set_var(c"AB=").unwrap();
        a.set_var(c"A=3").unwrap();
        assert![a.set_var(c"C=4").is_err()];
        assert![a.set_var(c"=4").is_err() && a.set_var(c"A").is_err()];
        assert![a.iter().eq([c"A=3", c"AB="])];
        // A full list is also null-terminated.
        assert![unsafe { *a.as_ptr().add(2) }.is_null()];
        assert![LinuxArgs::<2>::new().push_block(b"A=1\0B").is_err()];
        assert![unsafe { *LinuxArgs::<0>::new().as_ptr() }.is_null()];
    }
    #[test]
    fn linux_args_truncate() {
        let a = LinuxArgs::<2>::from_slice_truncate(&[c"a", c"b", c"c"]);
        assert![a.iter().eq([c"a", c"b"])];
        assert![LinuxArgs::<2>::from_slice(&[c"a", c"b", c"c"]).is_err()];

        let mut a = LinuxArgs::<2>::new();
        assert_eq![a.push_block_truncate(b"A=1\0"), 0];
        assert_eq![a.push_block_truncate(b"B=2\0C=3\0D="), 2];
        assert![a.iter().eq([c"A=1", c"B=2"])];
        // The last one is cut, though it would fit.
        assert_eq![LinuxArgs::<2>::new().push_block_truncate(b"A=1\0B="), 1];
    }
}
