use crate::{NonZeroU8, test_size_of};

test_size_of!(const () = 0 align 1; niche !Option);
test_size_of!(const NonZeroU8 = 1; niche Option);
test_size_of!(const usize = { 64: 8 align 8, 32: 4 align 4, 16: 2 });

#[test]
fn assert() {
    test_size_of!(assert u8 = 1; niche !Option);
    test_size_of!(assert [u16; 3] = { _: 6 align 2, 16a1: 6 align 1 });
}
