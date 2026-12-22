// Formats any carrier that writes its own magnitude.
// Only requested families expand into methods.
#[doc(hidden)]
#[macro_export]
macro_rules! __fmt_num_impl_custom· {
    (core $Type:ty) => {
        impl $Type {
            /// Writes the number into `buf` starting at `pos`,
            /// using exactly `fract_len` fractional digits.
            ///
            /// Returns the number of bytes written, or `0` if the buffer is too small.
            ///
            /// The operation is atomic: on failure, nothing is written.
            /// Negative values are preceded by the `'-'` sign.
            ///
            /// The carrier decides how the fractional digits are rounded.
            pub const fn write(self, buf: &mut [u8], pos: usize, fract_len: u16) -> usize {
                self.write_fmt(buf, pos, $crate::FmtNumConf::new_float(0, fract_len))
            }

            /// Writes the number into `buf` starting at `pos`,
            /// using the given formatting configuration.
            ///
            /// Returns the number of bytes written, or `0` if the buffer is too small.
            ///
            /// The operation is atomic: on failure, nothing is written.
            ///
            /// The emitted sign, any leading zero-padding and the number of fractional digits
            /// are controlled by `conf`.
            pub const fn write_fmt(self, buf: &mut [u8], mut pos: usize, conf: $crate::FmtNumConf)
                -> usize {
                use $crate::{is, whilst, write_at};
                let shape = self.measure_fmt(conf);
                let needed = shape.total();
                if needed > buf.len().saturating_sub(pos) { return 0; }
                if shape.prefix > 0 {
                    write_at![buf, +=pos, is![self.0.is_negative(), b'-', b'+']];
                }
                let zeros = shape.left - self._int_digits(conf.fract);
                whilst! { _i in 0..zeros; { write_at![buf, +=pos, b'0']; }}
                match self.0.write_abs(buf, pos, conf.fract) {
                    Ok(_) => needed,
                    Err(_) => panic!("`write_abs` must need the same length every time"),
                }
            }

            /// Returns the measured shape of the number to be formatted.
            pub const fn measure(self, fract_len: u16) -> $crate::FmtNumShape {
                self.measure_fmt($crate::FmtNumConf::new_float(0, fract_len))
            }

            /// Returns the measured shape of the number to be formatted,
            /// using the given formatting configuration.
            pub const fn measure_fmt(self, conf: $crate::FmtNumConf) -> $crate::FmtNumShape {
                use $crate::Cmp;
                let prefix = conf.sign.emit_sign(self.0.is_negative()) as u16;
                let digits = self._int_digits(conf.fract);
                let left = if conf.pad_sign && prefix > 0 { Cmp(digits + 1).max(conf.int) - 1 }
                else { Cmp(digits).max(conf.int) };
                $crate::FmtNumShape::new(prefix, left, conf.fract)
            }

            // The number of integral digits, once rounded to `fract_len` fractional digits.
            const fn _int_digits(self, fract_len: u16) -> u16 {
                match self.0.write_abs(&mut [], 0, fract_len) {
                    Err(needed) => (needed - fract_len as usize - (fract_len > 0) as usize) as u16,
                    Ok(_) => panic!("`write_abs` must write at least one digit"),
                }
            }
        }
    };
    // These only depend on the methods from `core`.
    (group $Type:ty) => { $crate::__fmt_num_impl_float!(group $Type, () | ()); };
    (bytes $Type:ty) => { $crate::__fmt_num_impl_float!(bytes $Type, () | ()); };
    (str $Type:ty) => { $crate::__fmt_num_impl_float!(str $Type, () | ()); };
    (string $Type:ty) => { $crate::__fmt_num_impl_float!(string $Type, () | ()); };
    ($unknown:ident $Type:ty) => {
        compile_error!(concat!("unknown fmt_num! family: ", stringify!($unknown)));
    };
}

#[doc(inline)]
pub use __fmt_num_impl_custom· as __fmt_num_impl_custom;
