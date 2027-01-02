//
//! Defines [`ShareVisual`].
//

use crate::{Pcg32, Rand, RandTry, is, unwrap, whilst};

#[doc = crate::_tags!(crypto namespace)]
/// Naor–Shamir visual secret sharing, selected by threshold `K` and share count `N`.
#[doc = crate::_doc_meta!{
    location("data/codec/crypto", struct ShareVisual),
    test_size_of2(ShareVisual<2, 2> = 0 align 1),
}]
/// A `(K, N)` scheme splits each pixel of a black-and-white secret into `N` shares.
/// Stacking any `K` of them reveals the pixel,
/// while fewer than `K` of them are independent of it.
///
/// Every share renders each secret pixel as [`SUBPIXELS`][Self::SUBPIXELS] subpixels,
/// stored in the low bits of a `u8` mask. A set bit is a black (opaque) subpixel
/// and a cleared bit a white (transparent) one, so stacking shares is a bitwise OR.
/// Once stacked, a black pixel has more black subpixels than a white one,
/// and the eye sees that difference as contrast.
///
/// Implemented forms:
/// - `ShareVisual<N, N>` for `N` in `2..=4`: all `N` shares are needed,
///   with `2^(N-1)` subpixels.
/// - `ShareVisual<2, N>` for `N` in `3..=8`: any two shares are enough,
///   with `N` rounded up to a power of two subpixels.
///
/// Other forms fail to compile when used.
///
/// # Randomness
/// Splitting a pixel consumes [`RAND_BITS`][Self::RAND_BITS] random bits, its *coins*.
/// [`split`][Self::split] takes them explicitly and is deterministic.
/// The suffixed methods draw them from the source their suffix names:
/// - [`split_pcg32`][Self::split_pcg32]: the canonical const-capable [`Pcg32`].
/// - [`split_rand`][Self::split_rand] and [`split_rand_try`][Self::split_rand_try]:
///   an infallible or a fallible random source.
///
/// Sources are drawn once per pixel, as a `u32` whose high bits become the coins,
/// so `split_pcg32` and `split_rand` produce the same shares from the same `Pcg32`.
///
/// The secrecy of the shares depends entirely on those bits:
/// they must be uniform, unpredictable, and fresh for every pixel.
/// A seeded PRNG like `Pcg32` gives reproducible shares,
/// which suits tests and demos but not secrets. For secrets, use a source
/// whose [`RandQualities`][crate::RandQualities] include `CRYPTOGRAPHIC`.
/// As with a one-time pad, reusing a share for two secrets reveals where they differ.
///
/// # Construction
/// Each form is defined by two basis matrices, [`BASIS_WHITE`][Self::BASIS_WHITE]
/// and [`BASIS_BLACK`][Self::BASIS_BLACK], with one row per share
/// and one column per subpixel.
///
/// Splitting selects a matrix and permutes its columns at random, as in the paper,
/// but draws the permutation from the XOR-translations of the subpixel positions.
/// Any `K - 1` rows of the two matrices differ by one such translation,
/// so this smaller group keeps the shares perfectly secret,
/// and applying it takes a few shifts and masks.
/// The cost is visual: each share shows fewer distinct patterns.
///
/// In the `(N, N)` forms the two matrices differ only in their last row,
/// which is complemented. The first `N - 1` shares carry random bits
/// and the last one carries the secret XORed with all of them.
///
/// # Rendering
/// A mask of 4 subpixels is a 2×2 [`Quadrant`] pattern, and a mask of 8 subpixels
/// a 2×4 [`Octant`] pattern, so a share can be shown as one terminal character
/// per secret pixel. Printed on transparencies, the shares can be stacked by hand.
///
/// [`Quadrant`]: crate::Quadrant
/// [`Octant`]: crate::Octant
///
/// # Examples
/// ```
/// use devela::{Pcg32, ShareVisual};
/// type Sv = ShareVisual<2, 2>;
///
/// // A seeded Pcg32 gives reproducible shares: fine for demos, not for secrets.
/// let mut rng = Pcg32::new(42, 54);
/// let white = Sv::split_pcg32(false, &mut rng);
/// let black = Sv::split_pcg32(true, &mut rng);
///
/// // Alone, every share is one of the same two half-patterns.
/// for share in white.iter().chain(&black) {
///     assert!(*share == 0b01 || *share == 0b10);
/// }
/// // Stacked, they reveal the secret pixel.
/// assert!(!Sv::reveal(Sv::stack(&white)));
/// assert!(Sv::reveal(Sv::stack(&black)));
/// ```
///
/// Three shares rendered as quadrant characters:
/// ```
/// # #[cfg(feature = "unitile")] {
/// use devela::{Quadrant, ShareVisual};
/// type Sv = ShareVisual<3, 3>;
///
/// let white = Sv::split(false, 0b01);
/// let black = Sv::split(true, 0b01);
/// assert_eq!(white.map(|s| Quadrant::encode(s).unwrap()), ['▄', '▌', '▚']);
/// assert_eq!(black.map(|s| Quadrant::encode(s).unwrap()), ['▄', '▌', '▞']);
///
/// assert_eq!(Quadrant::encode(Sv::stack(&white)), Some('▙')); // 3 of 4
/// assert_eq!(Quadrant::encode(Sv::stack(&black)), Some('█')); // 4 of 4
/// # }
/// ```
///
/// # Reference
/// - [Moni Naor and Adi Shamir, *Visual Cryptography*, EUROCRYPT
/// ’94.](https://link.springer.com/chapter/10.1007/BFb0053419)
/// - <https://en.wikipedia.org/wiki/Visual_cryptography>
#[derive(Debug)]
pub struct ShareVisual<const K: usize, const N: usize>;

/* constants */

impl<const K: usize, const N: usize> ShareVisual<K, N> {
    /// The minimum number of stacked shares that reveal the secret.
    pub const THRESHOLD: usize = K;

    /// The number of shares.
    pub const SHARES: usize = N;

    /// The number of subpixels that represent each secret pixel in every share.
    pub const SUBPIXELS: u32 = Self::subpixels();

    /// The number of random bits consumed to split each pixel.
    pub const RAND_BITS: u32 = Self::SUBPIXELS.trailing_zeros();

    /// The number of black subpixels of a white pixel,
    /// once at least `K` shares are stacked.
    pub const WHITE_WEIGHT: u32 = is![K == N, Self::SUBPIXELS - 1, 1];

    /// The minimum number of black subpixels of a black pixel,
    /// once at least `K` shares are stacked.
    pub const BLACK_WEIGHT: u32 = is![K == N, Self::SUBPIXELS, 2];

    /// The basis matrix for a white pixel, as one subpixel mask per share.
    pub const BASIS_WHITE: [u8; N] = Self::basis(false);

    /// The basis matrix for a black pixel, as one subpixel mask per share.
    pub const BASIS_BLACK: [u8; N] = Self::basis(true);
}

/* methods */

impl<const K: usize, const N: usize> ShareVisual<K, N> {
    /// Splits a secret pixel into `N` shares using explicit random coins.
    ///
    /// Returns one subpixel mask per share.
    /// Only the low [`RAND_BITS`][Self::RAND_BITS] bits of `coins` are used.
    /// See the [randomness requirements](Self#randomness).
    #[must_use]
    pub const fn split(black: bool, coins: u8) -> [u8; N] {
        let basis = is![black, Self::BASIS_BLACK, Self::BASIS_WHITE];
        let shift = coins & (Self::SUBPIXELS - 1) as u8;
        let mut shares = [0; N];
        whilst! { i in 0..N; shares[i] = translate(basis[i], shift) }
        shares
    }
    /// Splits a secret pixel into `N` shares, drawing its coins from a [`Pcg32`].
    ///
    /// Returns one subpixel mask per share.
    /// See the [randomness requirements](Self#randomness).
    #[must_use]
    pub const fn split_pcg32(black: bool, rng: &mut Pcg32) -> [u8; N] {
        Self::split(black, Self::high_bits(rng.next_u32()))
    }
    /// Splits a secret pixel into `N` shares, drawing its coins from an infallible source.
    ///
    /// Returns one subpixel mask per share.
    /// See the [randomness requirements](Self#randomness).
    #[must_use]
    pub fn split_rand<R: Rand + ?Sized>(black: bool, rng: &mut R) -> [u8; N] {
        // SAFETY: `Rand` requires `RandTry<Error = !>`,
        // so `split_rand_try` cannot return `Err`.
        unwrap![ok_guaranteed_or_ub Self::split_rand_try(black, rng)]
    }
    /// Splits a secret pixel into `N` shares, drawing its coins from a fallible source.
    ///
    /// Returns one subpixel mask per share, or the source's error.
    /// See the [randomness requirements](Self#randomness).
    pub fn split_rand_try<R: RandTry + ?Sized>(
        black: bool,
        rng: &mut R,
    ) -> Result<[u8; N], R::Error> {
        Ok(Self::split(black, Self::high_bits(rng.rand_try_next_u32()?)))
    }

    /// Stacks shares by overlaying their subpixels.
    ///
    /// Any subset of the shares of a pixel can be stacked, in any order.
    #[must_use]
    pub const fn stack(shares: &[u8]) -> u8 {
        let mut stacked = 0;
        whilst! { share in &shares; stacked |= *share }
        stacked
    }

    /// Returns whether a stack of at least `K` shares shows a black pixel.
    ///
    /// The result is meaningless for fewer than `K` shares.
    #[must_use]
    pub const fn reveal(stacked: u8) -> bool {
        stacked.count_ones() > Self::WHITE_WEIGHT
    }
}

/* helpers */

impl<const K: usize, const N: usize> ShareVisual<K, N> {
    /// Returns the number of subpixels, or fails for an unimplemented form.
    const fn subpixels() -> u32 {
        if K == N && N >= 2 && N <= 4 {
            1 << (N - 1)
        } else if K == 2 && N >= 3 && N <= 8 {
            (N as u32).next_power_of_two()
        } else {
            panic!("ShareVisual<K, N> implements <N, N> for N in 2..=4, and <2, N> for N in 3..=8")
        }
    }
    /// Returns the high [`RAND_BITS`][Self::RAND_BITS] bits of a random `u32` as coins.
    const fn high_bits(random: u32) -> u8 {
        (random >> (u32::BITS - Self::RAND_BITS)) as u8
    }
    /// Returns the rows of a basis matrix as subpixel masks.
    const fn basis(black: bool) -> [u8; N] {
        let mut rows = [0; N];
        if K == N {
            // Each subpixel `p` is a set of shares: shares `0..N-1` are the bits of `p`,
            // and share `N-1` completes it to an even (white) or odd (black) size.
            whilst! { p in 0..Self::SUBPIXELS; {
                whilst! { i in 0..N - 1; is![(p >> i) & 1 == 1, rows[i] |= 1 << p;] }
                is![(p.count_ones() % 2 == 1) != black, rows[N - 1] |= 1 << p;];
            }}
        } else {
            // White: every share uses subpixel 0. Black: share `i` uses subpixel `i`.
            whilst! { i in 0..N; rows[i] = 1 << is![black, i, 0] }
        }
        rows
    }
}

/// Moves the subpixel at position `p` to position `p ^ shift`, for `shift < 8`.
const fn translate(mask: u8, shift: u8) -> u8 {
    let mut m = mask;
    is![shift & 1 != 0, m = ((m & 0x55) << 1) | ((m >> 1) & 0x55);];
    is![shift & 2 != 0, m = ((m & 0x33) << 2) | ((m >> 2) & 0x33);];
    is![shift & 4 != 0, m = m.rotate_left(4);];
    m
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{NotEnoughElements, RandFake};

    /// Checks the secrecy and contrast of a form over all random outcomes.
    fn check_form<const K: usize, const N: usize>() {
        let outcomes = 1_usize << ShareVisual::<K, N>::RAND_BITS;
        assert_eq!(outcomes, ShareVisual::<K, N>::SUBPIXELS as usize);

        // Splitting depends only on the secret and coins, not on the selected subset.
        let mut splits = [[[0_u8; N]; 2]; 8];
        for (rand, pair) in splits[..outcomes].iter_mut().enumerate() {
            for (secret, shares) in [false, true].into_iter().zip(pair) {
                *shares = ShareVisual::<K, N>::split(secret, rand as u8);
                for &share in shares.iter() {
                    assert_eq!(share as u16 >> ShareVisual::<K, N>::SUBPIXELS, 0);
                }
            }
        }
        for subset in 1_u32..(1 << N) {
            let size = subset.count_ones() as usize;
            // OR only adds bits. Every larger stack contains a K-stack and is contained
            // in the full stack, so their weights bound all intermediate contrasts.
            is! { cfg!(miri) && K < size && size < N, continue }

            // The selected shares of each outcome, packed into a u64 to compare.
            let (mut white, mut black) = ([0_u64; 8], [0_u64; 8]);
            for (rand, pair) in splits[..outcomes].iter().enumerate() {
                for (secret, seen) in [(false, &mut white), (true, &mut black)] {
                    let shares = &pair[secret as usize];
                    let (mut packed, mut stacked) = (0_u64, 0_u8);
                    for (i, share) in shares.iter().enumerate() {
                        if subset & (1 << i) != 0 {
                            packed = (packed << 8) | *share as u64;
                            stacked |= share;
                        }
                    }
                    seen[rand] = packed;
                    if size >= K {
                        assert_eq!(ShareVisual::<K, N>::reveal(stacked), secret);
                        let weight = stacked.count_ones();
                        if secret {
                            assert!(weight >= ShareVisual::<K, N>::BLACK_WEIGHT);
                        } else {
                            assert_eq!(weight, ShareVisual::<K, N>::WHITE_WEIGHT);
                        }
                    }
                }
            }
            if size < K {
                // Fewer than K shares: same distribution for either secret.
                white[..outcomes].sort_unstable();
                black[..outcomes].sort_unstable();
                assert_eq!(white, black, "({K},{N}) subset {subset:b} leaks");
            }
        }
    }

    #[test]
    fn forms() {
        check_form::<2, 2>();
        check_form::<3, 3>();
        check_form::<4, 4>();
        check_form::<2, 3>();
        check_form::<2, 4>();
        check_form::<2, 5>();
        check_form::<2, 6>();
        check_form::<2, 7>();
        check_form::<2, 8>();
    }
    #[test]
    fn constants() {
        assert_eq!(ShareVisual::<2, 2>::SUBPIXELS, 2);
        assert_eq!(ShareVisual::<3, 3>::SUBPIXELS, 4);
        assert_eq!(ShareVisual::<4, 4>::SUBPIXELS, 8);
        assert_eq!(ShareVisual::<2, 3>::SUBPIXELS, 4);
        assert_eq!(ShareVisual::<2, 5>::SUBPIXELS, 8);
        assert_eq!(ShareVisual::<4, 4>::RAND_BITS, 3);
        assert_eq!(ShareVisual::<3, 3>::WHITE_WEIGHT, 3);
        assert_eq!(ShareVisual::<2, 6>::WHITE_WEIGHT, 1);
    }
    #[test]
    fn basis_matrices() {
        assert_eq!(ShareVisual::<2, 2>::BASIS_WHITE, [0b10, 0b10]);
        assert_eq!(ShareVisual::<2, 2>::BASIS_BLACK, [0b10, 0b01]);
        assert_eq!(ShareVisual::<3, 3>::BASIS_WHITE, [0b1010, 0b1100, 0b0110]);
        assert_eq!(ShareVisual::<3, 3>::BASIS_BLACK, [0b1010, 0b1100, 0b1001]);
        assert_eq!(ShareVisual::<2, 3>::BASIS_WHITE, [0b1, 0b1, 0b1]);
        assert_eq!(ShareVisual::<2, 3>::BASIS_BLACK, [0b1, 0b10, 0b100]);
    }
    #[test]
    fn translate_is_xor_of_positions() {
        for mask in 0..=u8::MAX {
            for shift in 0..8 {
                let mut expected = 0;
                for p in 0..8 {
                    expected |= ((mask >> (p ^ shift)) & 1) << p;
                }
                assert_eq!(translate(mask, shift), expected);
            }
        }
    }
    #[test]
    fn ignores_extra_coins() {
        type Sv = ShareVisual<3, 3>;
        assert_eq!(Sv::split(true, 0b1111_1101), Sv::split(true, 0b01));
    }
    #[test]
    fn const_evaluation() {
        const SHARES: [u8; 2] = ShareVisual::<2, 2>::split(true, 1);
        const STACKED: u8 = ShareVisual::<2, 2>::stack(&SHARES);
        const _: () = assert!(ShareVisual::<2, 2>::reveal(STACKED));
    }
    #[test]
    fn sources_use_high_bits() {
        type Sv = ShareVisual<4, 4>; // 3 random bits
        let mut rng = RandFake::<2>::new([0xA000_0000, 0x1FFF_FFFF]);
        assert_eq!(Sv::split_rand_try(true, &mut rng), Ok(Sv::split(true, 0b101)));
        assert_eq!(Sv::split_rand_try(true, &mut rng), Ok(Sv::split(true, 0b000)));
        assert_eq!(Sv::split_rand_try(true, &mut rng), Err(NotEnoughElements(Some(1))));
    }
    #[test]
    fn const_and_generic_pcg32_split_agree() {
        type Sv = ShareVisual<3, 3>;
        const PIXELS: [bool; 8] = [true, false, false, true, true, true, false, true];
        const SHARES: [[u8; 3]; 8] = {
            let mut rng = Pcg32::new(1, 2);
            let mut shares = [[0; 3]; 8];
            whilst! { i in 0..8; shares[i] = Sv::split_pcg32(PIXELS[i], &mut rng) }
            shares
        };
        let mut rng = Pcg32::new(1, 2);
        for (black, expected) in PIXELS.into_iter().zip(SHARES) {
            let shares = Sv::split_rand(black, &mut rng);
            assert_eq!(shares, expected);
            assert_eq!(Sv::reveal(Sv::stack(&shares)), black);
        }
    }
}
