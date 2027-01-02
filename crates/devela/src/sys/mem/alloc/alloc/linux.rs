//
//! Defines [`AllocLinuxMmap`].

use crate::{GlobalAlloc, Mem, MemLayout, Ptr, is};
#[cfg(target_os = "none")]
use crate::{LINUX_SYS, Linux};
#[cfg(target_os = "linux")]
use crate::{Libc, c_void};

#[doc = crate::_tags!(linux allocation)]
/// A Linux global memory allocator backed directly by anonymous `mmap`.
#[doc = crate::_doc_meta!{
    location("sys/mem/alloc", struct AllocLinuxMmap),
    test_size_of2(AllocLinuxMmap = 0 align 1),
}]
/// This allocator maps one anonymous private memory region per allocation
/// and unmaps it on deallocation.
///
/// It is intentionally simple:
/// - no freelist
/// - no size classes
/// - no coalescing
/// - no shared Rust allocator state
///
/// # Safety
/// This allocator is thread-safe in the sense that it keeps no mutable Rust state.
/// Synchronization is delegated to the kernel. Freestanding Linux programs use direct syscalls.
///
/// # Examples
/// ```ignore
/// use devela::AllocLinuxMmap;
///
/// #[global_allocator]
/// static ALLOCATOR: AllocLinuxMmap = AllocLinuxMmap::INIT;
/// ```
#[derive(Debug)]
pub struct AllocLinuxMmap;

impl AllocLinuxMmap {
    /// Initial value for `AllocLinuxMmap`.
    pub const INIT: Self = AllocLinuxMmap;
}

unsafe impl Sync for AllocLinuxMmap {}

#[derive(Clone, Copy)]
#[repr(C)]
struct AllocLinuxMmapHeader {
    base: *mut u8,
    len: usize,
}

unsafe impl GlobalAlloc for AllocLinuxMmap {
    /// Allocates memory with the given layout.
    #[allow(unused_variables, reason = "cross-platform")]
    unsafe fn alloc(&self, layout: MemLayout) -> *mut u8 {
        unsafe { linux_mmap_alloc_impl(layout) }.unwrap_or(Ptr::null_mut())
    }

    /// Allocates zeroed memory with the given layout.
    ///
    /// Anonymous Linux mappings are initially zero-filled.
    unsafe fn alloc_zeroed(&self, layout: MemLayout) -> *mut u8 {
        unsafe { self.alloc(layout) }
    }

    /// Deallocates memory with `munmap`.
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: MemLayout) {
        unsafe {
            is! { !ptr.is_null(), linux_mmap_dealloc_impl(ptr) }
        }
    }
}
#[rustfmt::skip]
unsafe fn linux_mmap_alloc_impl(layout: MemLayout) -> Option<*mut u8> {
    let size = layout.size().max(1);
    let align = layout.align();
    let header_len = size_of::<AllocLinuxMmapHeader>();
    // Extra `align` bytes leave enough room to align the user pointer after
    // the header while still storing metadata immediately before it.
    let map_len = size.checked_add(align)?.checked_add(header_len)?;
    #[cfg(target_os = "linux")]
    let base = unsafe {
        Libc::mmap(Ptr::null_mut(), map_len,
            Libc::PROT_READ | Libc::PROT_WRITE,
            Libc::MAP_PRIVATE | Libc::MAP_ANONYMOUS,
            -1, 0)
    };
    #[cfg(target_os = "linux")]
    let base = {
        is! { Libc::is_map_failed(base), return None }
        base.cast::<u8>()
    };
    #[cfg(target_os = "none")]
    let base = {
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        let nr = LINUX_SYS::MMAP2;
        #[cfg(target_arch = "x86_64")]
        let nr = LINUX_SYS::MMAP;
        #[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
        let nr = 222; // asm-generic mmap (mmap2 on RV32)
        // SAFETY: new anonymous private, readable and writable mapping, offset zero.
        let raw = unsafe { Linux::syscall6(nr, 0, map_len, 3, 0x22, usize::MAX, 0) };
        is! { (-4095..=0).contains(&raw), return None }
        raw as *mut u8
    };
    let start = unsafe { base.add(header_len) } as usize;
    let user = Mem::align_up(start, align) as *mut u8;
    let header = unsafe { user.cast::<AllocLinuxMmapHeader>().sub(1) };
    unsafe { header.write(AllocLinuxMmapHeader { base, len: map_len }); }
    Some(user)
}

unsafe fn linux_mmap_dealloc_impl(ptr: *mut u8) {
    let header = unsafe { ptr.cast::<AllocLinuxMmapHeader>().sub(1).read() };
    #[cfg(target_os = "none")]
    // SAFETY: the saved mapping and length belong to this allocation.
    let _ = unsafe { Linux::syscall2(LINUX_SYS::MUNMAP, header.base as usize, header.len) };
    #[cfg(target_os = "linux")]
    let _ = unsafe { Libc::munmap(header.base.cast::<c_void>(), header.len) };
}
