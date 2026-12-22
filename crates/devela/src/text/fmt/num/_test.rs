#![allow(dead_code, reason = "test-only formatter exercises a subset of generated methods")]

use super::{FmtNumConf as Conf, FmtNumGroup as Group, FmtNumSign as Sign, *};

// Preserve the old behavior tests against an explicitly generated test-only wrapper.
// This does not create any eager implementations in normal library builds.
fmt_num!(struct FmtNum: <> impl (
    i8, i16, i32, i64, i128, isize,
    u8, u16, u32, u64, u128, usize,
); core, group, bytes, str, string);
#[cfg(feature = "float")]
fmt_num!(impl FmtNum: <> (f32, f64); core, group, bytes, str, string);

/* float */

#[cfg(feature = "float")]
#[test] #[rustfmt::skip]
fn fmtnum_float() {
    let mut buf = [0u8; 8];

    let f = FmtNum(-1.2f32); assert_eq!(f.measure(1).total(), 4);
    let s = f.as_str_into(&mut buf, 1); assert_eq!(s, "-1.2");

    let f = FmtNum(1.2f32); assert_eq!(f.measure(0).total(), 1);
    let s = f.as_str_into(&mut buf, 0); assert_eq!(s, "1");

    let f = FmtNum(1.2f32); assert_eq!(f.measure(1).total(), 3);
    let s = f.as_str_into(&mut buf, 1); assert_eq!(s, "1.2");

    let f = FmtNum(1.2f32); assert_eq!(f.measure(2).total(), 4);
    let s = f.as_str_into(&mut buf, 2); assert_eq!(s, "1.20");
}

#[cfg(feature = "float")]
#[test] #[rustfmt::skip]
fn fmtnum_float_conf() {
    let mut buf = [0u8; 8];
    let mut c = Conf::new();

    let f = FmtNum(-1.2f32);
    let s = f.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-1");
    c.set_fract(3);
    let s = f.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-1.200");
    c.set_int(2);
    let s = f.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-01.200");
    c.set_pad_sign(true);
    let s = f.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-1.200");
    c.set_sign(Sign::Never);
    let s = f.as_str_into_fmt(&mut buf, c); assert_eq!(s, "01.200");
}

#[cfg(feature = "float")]
#[test]
fn fmtnum_float_group_basic() {
    let mut buf = [0u8; 32];
    let g = Group::new().with_left(3, '_').with_right(3, '_');
    let c = Conf::new_float(0, 6);

    let len = FmtNum(1234.56789_f64).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"1_234.567_890");

    // groups count from the radix outward
    let len = FmtNum(1234.0625_f64).write_group(&mut buf, 0, c.with_fract(4), g);
    assert_eq!(&buf[..len], b"1_234.062_5");
    let len = FmtNum(1234.0625_f64).write_group(&mut buf, 0, c.with_fract(5), g);
    assert_eq!(&buf[..len], b"1_234.062_50");
}

#[cfg(feature = "float")]
#[test] #[rustfmt::skip]
fn fmtnum_float_fract_leading_zeros() {
    let mut buf = [0u8; 16];
    let f = FmtNum(1.0625f64);
    assert_eq!(f.as_str_into(&mut buf, 0), "1");
    assert_eq!(f.as_str_into(&mut buf, 1), "1.0");
    assert_eq!(f.as_str_into(&mut buf, 2), "1.06");
    assert_eq!(f.as_str_into(&mut buf, 6), "1.062500");
    assert_eq!(f.as_str_into_fmt(&mut buf, Conf::new_float(2, 4)), "01.0625");
    let len = FmtNum(-1234.00390625f64).write_group(&mut buf, 0, Conf::new_float(0, 6),
        Group::new().with_left(3, '_').with_right(3, '_'));
    assert_eq!(&buf[..len], b"-1_234.003_906");
}

/* integers */

#[test]
fn fmtnum_int_signed() {
    let mut buf = [0u8; 8];

    // unsigned
    let len = FmtNum(0i32).write(&mut buf, 0);
    assert_eq!(&buf[..len], b"0");

    let len = FmtNum(u8::MAX).write(&mut buf, 0);
    assert_eq!(&buf[..len], b"255");

    // signed
    let len = FmtNum(-12_i32).write(&mut buf, 0);
    assert_eq!(&buf[..len], b"-12");

    let len = FmtNum(i8::MIN).write(&mut buf, 0);
    assert_eq!(&buf[..len], b"-128");
}

#[test]
fn fmtnum_int_unsigned() {
    let mut buf = [0u8; 8];
    let len = FmtNum(255u8).write(&mut buf, 0);
    assert_eq!(&buf[..len], b"255");
}

#[test]
fn fmtnum_int_truncation() {
    let mut buf = [0u8; 2];
    let len = FmtNum(1234u32).write(&mut buf, 0);
    // digits not written, since there's not enough space for all four digits
    assert_eq!(len, 0);
    assert_eq!(&buf, b"\0\0");

    // For negative numbers the sign should not be written wither
    let len = FmtNum(-123i32).write(&mut buf, 0);
    assert_eq!(len, 0);
    assert_eq!(&buf, b"\0\0");
}

#[test] #[rustfmt::skip]
fn fmtnum_int_conf() {
    let mut buf = [0u8; 8];
    let mut c = Conf::new();

    let i = FmtNum(-42_i32);
    let s = i.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-42");
    c.set_fract(3);
    let s = i.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-42");
    c.set_int(4);
    let s = i.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-0042");
    c.set_pad_sign(true);
    let s = i.as_str_into_fmt(&mut buf, c); assert_eq!(s, "-042");
    c.set_sign(Sign::Never);
    let s = i.as_str_into_fmt(&mut buf, c); assert_eq!(s, "0042");
}

/* grouping */

#[test]
fn fmtnum_int_group_basic() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new();

    let len = FmtNum(1234567_i32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"1_234_567");
}
#[test]
fn fmtnum_int_group_with_padding() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new().with_int(8);

    let len = FmtNum(42_i32).write_group(&mut buf, 0, c, g);
    // Left block width is 8, grouping-aware.
    assert_eq!(&buf[..len], b"0_000_042");
}
#[test]
fn fmtnum_int_group_negative() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new();

    let len = FmtNum(-123456_i32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"-123_456");
}
#[test]
fn fmtnum_int_group_exact_width() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new();

    let len = FmtNum(999_i32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"999");
}
#[test]
fn fmtnum_int_group_disabled() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3); // no separator
    let c = Conf::new();

    let len = FmtNum(123456_i32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"123456");
}

#[test]
fn fmtnum_uint_group_basic() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new();

    let len = FmtNum(1234567u32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"1_234_567");
}

#[test]
fn fmtnum_uint_group_with_padding() {
    let mut buf = [0u8; 16];
    let g = Group::new().with_left_len(3).with_left_sep('_');
    let c = Conf::new().with_int(8);

    let len = FmtNum(42u32).write_group(&mut buf, 0, c, g);
    assert_eq!(&buf[..len], b"0_000_042");
}

/* custom carriers */

mod custom {
    use super::*;
    use crate::fixed;

    fixed! { struct Q16: (i32, 16) impl; ops(base, fmt); }
    fmt_num!(struct Concrete: ([Q16]) impl; core);
    fmt_num!(struct Mixed: <>);
    fmt_num!(impl Mixed: <> (i32, [Q16], u8, [Limbs]); core, group, bytes, str, string);

    /// A 256-bit unsigned integer, in little-endian limbs.
    #[derive(Clone, Copy)]
    struct Limbs([u32; 8]);
    impl Limbs {
        const fn is_negative(self) -> bool {
            false
        }
        const fn write_abs(
            mut self,
            buf: &mut [u8],
            pos: usize,
            fract_len: u16,
        ) -> Result<usize, usize> {
            let (mut digits, mut len) = ([0u8; 78], 0);
            loop {
                let (mut rem, mut zero, mut i) = (0, true, 8);
                while i > 0 {
                    i -= 1;
                    let n = (rem << 32) | self.0[i] as u64;
                    self.0[i] = (n / 10) as u32;
                    rem = n % 10;
                    zero &= self.0[i] == 0;
                }
                digits[len] = b'0' + rem as u8;
                len += 1;
                if zero {
                    break;
                }
            }
            let needed = len + (fract_len > 0) as usize + fract_len as usize;
            if buf.len().saturating_sub(pos) < needed {
                return Err(needed);
            }
            let mut i = 0;
            while i < needed {
                buf[pos + i] = if i < len {
                    digits[len - 1 - i]
                } else if i == len {
                    b'.'
                } else {
                    b'0'
                };
                i += 1;
            }
            Ok(needed)
        }
    }
    const GROUP: Group = Group::new().with_left(3, '_').with_right(3, '_');

    #[test]
    fn fixed_conf() {
        let mut buf = [0u8; 16];
        let x = Mixed(Q16::from_f64(-2.75));
        assert_eq!(x.as_str_into(&mut buf, 2), "-2.75");
        assert_eq!(x.as_str_into(&mut buf, 0), "-3"); // rounds
        assert_eq!(x.measure(2).total(), 5);
        let c = Conf::new_float(3, 1);
        assert_eq!(x.as_str_into_fmt(&mut buf, c), "-002.8");
        assert_eq!(x.as_str_into_fmt(&mut buf, c.with_pad_sign(true)), "-02.8");
        assert_eq!(x.as_str_into_fmt(&mut buf, c.with_sign(Sign::Never)), "002.8");
        let pos = Mixed(Q16::from_f64(9.96));
        assert_eq!(pos.as_str_into_fmt(&mut buf, c.with_sign(Sign::Always)), "+010.0");
        assert_eq!(Concrete(pos.0).write(&mut buf, 0, 3), 5);
        assert_eq!(&buf[..5], b"9.960");

        // atomic
        let mut short = [b'!'; 4];
        assert_eq!(x.write(&mut short, 0, 2), 0);
        assert_eq!(x.write(&mut short, 9, 0), 0);
        assert_eq!(&short, b"!!!!");
    }
    #[test]
    fn groups() {
        const FIXED: ([u8; 16], usize) = {
            let mut buf = [0; 16];
            let x = Mixed(Q16::from_f64(-1234.0625));
            let len = x.write_group(&mut buf, 0, Conf::new_float(0, 6), GROUP);
            (buf, len)
        };
        assert_eq!(&FIXED.0[..FIXED.1], b"-1_234.062_500");

        let mut buf = [0u8; 128];
        // rounding adds an integral digit, and with it a group
        let x = Mixed(Q16::from_f64(999.96));
        let len = x.write_group(&mut buf, 0, Conf::new_float(0, 1), GROUP);
        assert_eq!(&buf[..len], b"1_000.0");
        let len = Mixed(-1234567_i32).write_group(&mut buf, 0, Conf::new(), GROUP);
        assert_eq!(&buf[..len], b"-1_234_567");

        let max = Mixed(Limbs([u32::MAX; 8]));
        let len = max.write_group(&mut buf, 0, Conf::new(), GROUP);
        assert_eq!(len, max.measure_group(Conf::new(), GROUP).total());
        assert_eq!(
            core::str::from_utf8(&buf[..len]),
            Ok("115_792_089_237_316_195_423_570_985_008_687_907_853_269_984_665_640_564_\
                039_457_584_007_913_129_639_935")
        );
    }
}
