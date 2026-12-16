//! Downstream probe for root-independent expression macros.
//!
//! Check this package in isolation so other sentry packages do not unify
//! additional devela features into the zero-domain configuration.

#![no_std]
#![forbid(unsafe_code)]

const fn from_root() -> usize {
    use devela::{is, lets, punroll, sf, whilst};

    lets![values = punroll![4 [] |i| i + 1], mut sum = 0];
    whilst![value in &values; sum += *value];
    sf! { is![sum == 10, sum, 0] }
}

const fn from_all() -> usize {
    use devela::all::{is, lets, punroll, sf, whilst};

    lets![(a, b) = punroll![2 () |i| i + 1], mut sum = a + b];
    sf! { whilst![i in 0..3; sum += i]; }
    is![let Some(value) = Some(sum), value, 0]
}

const _: () = {
    assert!(from_root() == 10);
    assert!(from_all() == 6);
};

#[test]
fn expression_macros() {
    assert_eq!(from_root(), 10);
    assert_eq!(from_all(), 6);
}

// All four UTF-8 widths, fixed and dynamic indexed operations, and the public
// boot paths must work with no domain roots selected.
const fn indexed() -> [u8; 12] {
    use devela::boot::{read_at, write_at};
    let mut bytes = [0u8; 12];
    let mut pos = 0;
    write_at!(bytes, +=pos, #'A', #'µ', #'€', #'𐀀', @2 *b"ok");
    assert!(pos == bytes.len());
    let mut dst = [0u8; 12];
    let head = read_at!(bytes, 0, @4);
    let mut off = 0;
    devela::all::write_at!(dst, +=off, @4 head);
    let mut tail = [0u8; 8];
    assert!(devela::read_at!(bytes, 4, @tail) == 12);
    devela::write_at!(dst, +=off, @tail);
    assert!(off == 12);
    dst
}

const _: () = {
    use devela::boot::rust::NonZeroU8;
    assert!(core::mem::size_of::<NonZeroU8>() == 1);
    let bytes = indexed();
    assert!(bytes[0] == b'A');
    assert!(bytes[11] == b'k');
};

#[test]
fn indexed_and_public_boot() {
    assert_eq!(&indexed(), "Aµ€𐀀ok".as_bytes());
    assert_eq!(devela::boot::is![true, 1, 2], 1);
}

#[test]
fn grouped_boot() {
    use devela::boot::{
        base::code::is,
        meta::{CONST, items},
    };
    CONST! { VALUE = 7 }
    items! { const N: u8 = VALUE!(); }
    mod exports {
        use devela::boot::meta::mods_out;
        mod value {
            pub const VALUE: u8 = 7;
        }
        mods_out! { _mods { pub use super::value::VALUE; } }
    }
    assert_eq!(is![true, N, 0], exports::VALUE);
    assert_eq!(devela::boot::is![true, N, 0], N);
}

// External policy expansion remains available without yard or any domain root.
devela::_devela_policy! {
    item_gate unsafe:"unsafe_hint",
    const POLICY_VALUE: u8 = 7;
}

const _: () = {
    assert!(devela::unwrap![some Some(POLICY_VALUE)] == 7);
    assert!(devela::all::unwrap![ok Ok::<_, ()>(7)] == 7);
    assert!(devela::boot::unwrap![some_or None::<u8>, 7] == 7);
    assert!(devela::boot::base::code::unwrap![sok Some(Ok::<_, ()>(7))] == 7);
    // SAFETY: the selected variants are present.
    assert!(devela::all_::_boot::unwrap![some_guaranteed_or_ub Some(7)] == 7);
    assert!(devela::boot::unwrap![ok_guaranteed_or_ub Ok::<_, ()>(7)] == 7);
    assert!(devela::unwrap![sok_guaranteed_or_ub Some(Ok::<_, ()>(7))] == 7);
};

#[test]
fn flat_boot() {
    use devela::all_::_boot::*;
    CONST! { VALUE = 7 }
    let n = unwrap![some NonZeroU8::new(VALUE!())];
    assert_eq!(n.get(), 7);
}

// Lowered identities remain available without their semantic roots.
const _: () = {
    use devela::boot::base::{code::Mismatch, geom::Boundary1d, num::Sign};

    let mismatch = Mismatch { need: 2_u8, have: 1_u8, info: "" };
    assert!(mismatch.need == 2 && mismatch.have == 1);
    let _: devela::Mismatch<u8, u8> = mismatch;
    assert!(matches!(Boundary1d::Lower, devela::Boundary1d::Lower));
    assert!(matches!(Sign::Positive, devela::Sign::Positive));
};

// Elemental initialization and bitwise operations are available without code or num.
const _: () = {
    use devela::boot::ConstInit;
    assert!(u8::INIT == 0);
    assert!(!bool::INIT);
    assert!(<Option<u8>>::INIT.is_none());
    assert!(matches!(<Result<u8, ()>>::INIT, Ok(0)));
    assert!(<*const u8>::INIT.is_null());
    assert!(<u8 as devela::ConstInit>::INIT == 0);
    assert!(<u8 as devela::all::ConstInit>::INIT == 0);
    assert!(<u8 as devela::all_::_boot::ConstInit>::INIT == 0);

    assert!(devela::bitwise![mask u8; 2..=5] == 0b0011_1100);
    assert!(devela::all::bitwise![mask u128; 0..=127] == u128::MAX);
    assert!(devela::boot::bitwise![insert 0_u8, 3_u8; 2..=5] == 12);
    assert!(devela::boot::base::num::bitwise![@inline extract 12_u8; 2..=5] == 3);
    assert!(devela::all_::_boot::bitwise![test 128_u8; bit 7]);
};

// Lowered construction macros and memory, text and code vocabulary
// work from outside the crate without any domain root.
devela::set! {
    /// A set defined without the `data` root.
    pub struct Flags(u8) {
        A = 0;
        B = 1;
        BOTH = 0, 1;
    }
}

const _: () = {
    use devela::boot::base::sys::{BitSized, ByteSized};
    assert!(Flags::A.with_b().bits() == Flags::BOTH.bits());
    assert!(<Flags as BitSized<2>>::BIT_SIZE == 2);
    assert!(<Flags as BitSized<2>>::MIN_BYTE_SIZE == 1);
    assert!(<u32 as ByteSized>::BYTE_SIZE == 4);
    assert!(<u32 as devela::ByteSized>::BYTE_ALIGN == 4);

    let (mut a, mut b) = (1, 2);
    devela::cswap![a, b];
    assert!(a == 2 && b == 1);
    devela::boot::cswap![mut: a, b];
    assert!(a == 1 && b == 2);
};

#[test]
fn lowered_traits() {
    use core::fmt::Write;
    use devela::{ByteSized, DebugExt, ReprMode};

    struct Text([u8; 32], usize);
    impl Write for Text {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            self.0[self.1..self.1 + s.len()].copy_from_slice(s.as_bytes());
            self.1 += s.len();
            Ok(())
        }
    }
    let mut text = Text([0; 32], 0);
    write!(text, "{:?}", Flags::BOTH.debug_with(&ReprMode::Named)).unwrap();
    assert_eq!(&text.0[..text.1], b"Flags(A | B)");

    struct Id(u8);
    devela::impl_trait! { fmt::Display for Id |self, f| write!(f, "#{}", self.0) }
    text.1 = 0;
    write!(text, "{}", Id(7)).unwrap();
    assert_eq!(&text.0[..text.1], b"#7");

    assert_eq!(0_usize.ptr_size_ratio(), [1, 1]);
    assert_eq!("".ptr_size_ratio(), [1, 2]);
}

// Every form of `slice!` works without any domain root,
// because it moves together with the methods it calls.
const _: () = {
    use devela::{OptRes, Slice, Str, slice};

    let bytes = b"abcdef";
    assert!(Slice::<u8>::eq(slice![bytes, 1, ..3], b"bc"));
    assert!(Slice::<u8>::eq(slice![bytes, 1, ..=3], b"bcd"));
    assert!(slice![checked bytes, ..9].is_none());
    let mut buf = [0_u8; 4];
    assert!(Slice::copy_into(slice![mut &mut buf, 1, ..], 0, b"xyz!") == 3);
    assert!(Slice::<u8>::eq(&buf, b"\0xyz"));

    let text = "añb";
    assert!(slice![str text, 1, ..].len() == 3);
    assert!(slice![str_checked text, ..2].is_none());
    assert!(Str::range_to(text, 3).len() == 3);

    let res: OptRes<u8, ()> = Some(Ok(3));
    assert!(matches!(res, Some(Ok(3))));
};
