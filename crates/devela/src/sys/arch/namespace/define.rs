//
//! Defines the [`Arch`] namespace.
//

#[doc = crate::_tags!(platform namespace)]
/// Arch-related functionality.
#[doc = crate::_doc_meta!{
    location("sys/arch", struct Arch),
    test_size_of2(Arch = 0 align 1),
}]
/// > If you are on this architecture, here is what the CPU itself can do.
///
/// # Methods
/// - Architecture-specific instructions
///   - [Portable abstractions](#portable-abstractions-over-architecture-dependent-instructions)
///   - [x86 or x86_64 instructions](#x86-or-x86_64-instructions)
///   - [arm instructions](#arm-instructions)
///   - [AArch64 instructions](#aarch64-instructions)
///   - [riscv instructions](#riscv-instructions)
///   - [AVR instructions](#avr-instructions)
#[derive(Debug)]
pub struct Arch;
