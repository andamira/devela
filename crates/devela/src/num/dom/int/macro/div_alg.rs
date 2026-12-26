//
//! Shared primitive-carrier division and rounding for `Int` and [`int!`][crate::int].
//

/// Division algorithms shared by primitive-backed integer types.
///
/// Division by zero and signed `MIN / -1` retain the native integer panic behavior.
/// Nearest rounding compares `|remainder|` with `|divisor| - |remainder|`,
/// avoiding overflow from `2 * remainder` or signed `abs(MIN)`.
#[doc(hidden)]
#[macro_export]
macro_rules! __int_div_alg· {
    /* truncated quotient and remainder */
    (signed div_rem $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        [a / b, a % b]
    }};
    (unsigned div_rem $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        [a / b, a % b]
    }};

    /* directed rounding */
    (signed div_ceil $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        let (q, r) = (a / b, a % b);
        if r != 0 && (r > 0) == (b > 0) { q + 1 } else { q }
    }};
    (signed div_floor $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        let (q, r) = (a / b, a % b);
        if r != 0 && (r > 0) != (b > 0) { q - 1 } else { q }
    }};
    (unsigned div_ceil $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        let (q, r) = (a / b, a % b);
        if r != 0 { q + 1 } else { q }
    }};
    (unsigned div_floor $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        a / b
    }};

    /* nearest rounding, with selectable tie policy */
    ($kind:ident div_ties_away $t:ty; $a:expr, $b:expr) => {
        $crate::__int_div_alg!(%nearest $kind away $t; $a, $b)
    };
    ($kind:ident div_ties_towards $t:ty; $a:expr, $b:expr) => {
        $crate::__int_div_alg!(%nearest $kind towards $t; $a, $b)
    };
    ($kind:ident div_ties_even $t:ty; $a:expr, $b:expr) => {
        $crate::__int_div_alg!(%nearest $kind even $t; $a, $b)
    };
    ($kind:ident div_ties_odd $t:ty; $a:expr, $b:expr) => {
        $crate::__int_div_alg!(%nearest $kind odd $t; $a, $b)
    };

    (%nearest signed $tie:ident $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        let (q, r) = (a / b, a % b);
        if r == 0 {
            q
        } else {
            let rem = r.unsigned_abs();
            let complement = b.unsigned_abs() - rem;
            if rem > complement
                || (rem == complement && !$crate::__int_div_alg!(%tie_keep $tie; q))
            {
                if (a < 0) != (b < 0) { q - 1 } else { q + 1 }
            } else {
                q
            }
        }
    }};
    (%nearest unsigned $tie:ident $t:ty; $a:expr, $b:expr) => {{
        let a: $t = $a;
        let b: $t = $b;
        let (q, r) = (a / b, a % b);
        if r == 0 {
            q
        } else {
            let complement = b - r;
            if r > complement
                || (r == complement && !$crate::__int_div_alg!(%tie_keep $tie; q))
            {
                q + 1
            } else {
                q
            }
        }
    }};
    (%tie_keep away; $q:expr) => { false };
    (%tie_keep towards; $q:expr) => { true };
    (%tie_keep even; $q:expr) => { $q % 2 == 0 };
    (%tie_keep odd; $q:expr) => { $q % 2 != 0 };
}
pub use __int_div_alg· as __int_div_alg;

#[cfg(test)]
mod _test {
    use crate::Int;

    macro_rules! signed_edges {
        ($t:ty) => {{
            let min = <$t>::MIN;
            let max = <$t>::MAX;
            assert_eq!(crate::__int_div_alg!(signed div_rem $t; -7, 3), [-2, -1]);
            assert_eq!(crate::__int_div_alg!(signed div_ceil $t; -7, 3), -2);
            assert_eq!(crate::__int_div_alg!(signed div_floor $t; -7, 3), -3);
            assert_eq!(crate::__int_div_alg!(signed div_ties_away $t; -5, 2), -3);
            assert_eq!(crate::__int_div_alg!(signed div_ties_towards $t; -5, 2), -2);
            assert_eq!(crate::__int_div_alg!(signed div_ties_even $t; -5, 2), -2);
            assert_eq!(crate::__int_div_alg!(signed div_ties_odd $t; -5, 2), -3);
            assert_eq!(crate::__int_div_alg!(signed div_ties_even $t; 3, -2), -2);
            assert_eq!(crate::__int_div_alg!(signed div_ties_odd $t; 3, -2), -1);
            assert_eq!(crate::__int_div_alg!(signed div_ties_away $t; max, min), -1);
            assert_eq!(crate::__int_div_alg!(signed div_ties_towards $t; max, min), -1);
            assert_eq!(crate::__int_div_alg!(signed div_rem $t; min, min), [1, 0]);
            assert_eq!(Int(max).div_ties_away(min), Int(-1));
        }};
    }
    macro_rules! unsigned_edges {
        ($t:ty) => {{
            let max = <$t>::MAX;
            assert_eq!(crate::__int_div_alg!(unsigned div_rem $t; 7, 3), [2, 1]);
            assert_eq!(crate::__int_div_alg!(unsigned div_ceil $t; 7, 3), 3);
            assert_eq!(crate::__int_div_alg!(unsigned div_floor $t; 7, 3), 2);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_away $t; 3, 4), 1);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_towards $t; 3, 4), 1);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_even $t; 5, 2), 2);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_odd $t; 5, 2), 3);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_away $t; max - 1, max), 1);
            assert_eq!(crate::__int_div_alg!(unsigned div_ties_even $t; max, max), 1);
            assert_eq!(Int(3 as $t).div_ties_away(4), Int(1));
        }};
    }

    #[test]
    fn signed_extrema_and_ties() {
        signed_edges!(i8);
        signed_edges!(i16);
        signed_edges!(i32);
        signed_edges!(i64);
        signed_edges!(i128);
        signed_edges!(isize);
    }
    #[test]
    fn unsigned_extrema_and_ties() {
        unsigned_edges!(u8);
        unsigned_edges!(u16);
        unsigned_edges!(u32);
        unsigned_edges!(u64);
        unsigned_edges!(u128);
        unsigned_edges!(usize);
    }

    const _: () = {
        assert!(crate::__int_div_alg!(signed div_ties_away i8; i8::MIN, -3) == 43);
        assert!(crate::__int_div_alg!(unsigned div_ties_even u8; u8::MAX, 254) == 1);
        assert!(crate::__int_div_alg!(signed div_floor i32; -7, 3) == -3);
    };

    #[test]
    #[should_panic]
    fn division_by_zero_panics() {
        let _ = Int(7i32).div_ties_even(0);
    }
    #[test]
    #[should_panic]
    fn signed_overflow_panics() {
        let _ = Int(i32::MIN).div_ceil(-1);
    }
}
