use crate::Slice;

/// # Copying methods for byte slices.
#[rustfmt::skip]
impl Slice<u8> {
    /// Copies bytes from `src` into `dst` starting at `dst_pos`, up to the remaining capacity.
    ///
    /// Returns the number of bytes copied (possibly less than `src.len()` if truncated).
    ///
    /// # Examples
    /// ```
    /// use devela::Slice;
    ///
    /// let mut buf = [0u8; 4];
    /// assert_eq!(Slice::copy_into(&mut buf, 1, b"abc"), 3);
    /// assert_eq!(&buf, b"\0abc");
    /// ```
    #[must_use]
    pub const fn copy_into(dst: &mut [u8], dst_pos: usize, src: &[u8]) -> usize {
        let remaining = dst.len().saturating_sub(dst_pos);
        let len = if src.len() < remaining { src.len() } else { remaining };
        let dst = Slice::range_mut(dst, dst_pos, dst_pos + len);
        let src = Slice::range_to(src, len);
        dst.copy_from_slice(src);
        len
    }

    /// Copies UTF-8 bytes from `src` into `dst` starting at `dst_pos`,
    /// truncating only at valid UTF-8 character boundaries.
    ///
    /// Returns the number of bytes copied (never splits a character).
    ///
    /// # Examples
    /// ```
    /// use devela::Slice;
    ///
    /// // 'o' (1 byte) would fit, but 'ø' (2 bytes) must be dropped
    /// let mut buf = [0u8; 5];
    /// assert_eq!(Slice::copy_str_into(&mut buf, 0, "hellø"), 4);
    /// assert_eq!(&buf[..4], b"hell");
    /// ```
    #[must_use] #[rustfmt::skip]
    pub const fn copy_str_into(dst: &mut [u8], dst_pos: usize, src: &str) -> usize {
        let src_bytes = src.as_bytes();
        let remaining = dst.len().saturating_sub(dst_pos);
        if remaining == 0 { return 0; }
        let mut len = if src_bytes.len() < remaining { src_bytes.len() } else { remaining };
        // backtrack to nearest valid UTF-8 boundary
        while len > 0 && !src.is_char_boundary(len) { len -= 1; }
        let dst = Slice::range_mut(dst, dst_pos, dst_pos + len);
        let src = Slice::range_to(src_bytes, len);
        dst.copy_from_slice(src);
        len
    }

    /// Copies bytes from a UTF-8–encoded slice into `dst` starting at `dst_pos`,
    /// truncating only at valid UTF-8 character boundaries.
    ///
    /// Returns the number of bytes copied (never splits a UTF-8 sequence).
    ///
    /// # Examples
    /// ```
    /// use devela::Slice;
    ///
    /// // 'o' (1 byte) would fit, but 'ø' (2 bytes) must be dropped
    /// let mut buf = [0u8; 5];
    /// assert_eq!(Slice::copy_utf8_into(&mut buf, 0, "hellø".as_bytes()), 4);
    /// assert_eq!(&buf[..4], b"hell");
    /// ```
    #[must_use] #[rustfmt::skip]
    pub const fn copy_utf8_into(dst: &mut [u8], dst_pos: usize, src: &[u8]) -> usize {
        let remaining = dst.len().saturating_sub(dst_pos);
        if remaining == 0 { return 0; }
        let mut len = if src.len() < remaining { src.len() } else { remaining };
        // backtrack while the first excluded byte is a UTF-8 continuation byte (0b10xx_xxxx)
        while len > 0 && len < src.len() && src[len] & 0xC0 == 0x80 { len -= 1; }
        let dst = Slice::range_mut(dst, dst_pos, dst_pos + len);
        let src = Slice::range_to(src, len);
        dst.copy_from_slice(src);
        len
    }
}
