//
//! File metadata and type classification.
//!
//! Contains structures and constants used to query file metadata and determine file types.
//!
//! Defines `LinuxFileType`, [`LinuxStat`].
//

#![allow(non_camel_case_types)]

#[cfg(not(miri))]
use crate::LINUX_S_IFMT;
use crate::c_uint;

#[doc = crate::_tags!(linux fs)]
/// A Linux file type.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/io", enum LinuxFileType),
    test_size_of2(LinuxFileType = 8 align 4; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LinuxFileType {
    /// A regular file.
    File,

    /// A directory.
    Directory,

    /// A symbolic link.
    Symlink,

    /// A character device.
    CharDevice,

    /// A block device.
    BlockDevice,

    /// A FIFO.
    Fifo,

    /// A socket.
    Socket,

    /// An unknown or unsupported file type.
    Unknown(c_uint),
}

#[cfg(not(miri))]
#[doc = crate::_tags!(linux fs abi)]
/// File status returned by Linux stat system calls ([man 2 stat]).
#[doc = crate::_doc_meta!{
    location("sys/os/linux/io", struct LinuxStat),
    #[cfg(target_arch = "x86_64")]
    test_size_of2(LinuxStat = 144 align 8),
    #[cfg(target_arch = "x86")]
    test_size_of2(LinuxStat = { 32: 104 align 8, 32a4: 96 align 4 }),
    #[cfg(any(target_arch = "arm", all(target_arch = "x86", not(target_u64_align4))))]
    test_size_of2(LinuxStat = 104 align 8),
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    test_size_of2(LinuxStat = 128 align 8),
}]
///
/// It has the kernel's layout for each architecture:
/// - x86-64: `struct stat`.
/// - x86 and ARM: `struct stat64`, with 64-bit sizes and inodes (`stat64`, `fstat64`).
/// - AArch64, RISC-V and others: the generic `struct stat`.
///   RISC-V RV32 has no stat syscalls: it's filled from `statx`.
///
/// Some field types differ between layouts. The methods return the same types everywhere.
///
/// [man 2 stat]: https://man7.org/linux/man-pages/man2/stat.2.html
#[repr(C)]
#[derive(Debug, Default)]
pub struct LinuxStat {
    /// Device ID containing file.
    pub st_dev: u64,

    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    _pad0: [u8; 4],
    // The low 32 bits of the inode number, kept for old binaries.
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    _st_ino32: u32,
    /// Inode number.
    #[cfg(not(any(target_arch = "x86", target_arch = "arm")))]
    pub st_ino: u64,

    /// Hard link count.
    #[cfg(target_arch = "x86_64")]
    pub st_nlink: u64,
    /// File type and mode.
    pub st_mode: u32,
    /// Hard link count.
    #[cfg(not(target_arch = "x86_64"))]
    pub st_nlink: u32,

    /// User ID of owner.
    pub st_uid: u32,
    /// Group ID of owner.
    pub st_gid: u32,
    #[cfg(target_arch = "x86_64")]
    _pad0: u32,

    /// Device ID (if special file).
    pub st_rdev: u64,
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    _pad3: [u8; 4],
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    _pad1: u64,

    /// Total size, in bytes.
    pub st_size: i64,

    /// Block size for filesystem I/O.
    #[cfg(target_arch = "x86_64")]
    pub st_blksize: i64,
    /// Block size for filesystem I/O.
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    pub st_blksize: u32,
    /// Block size for filesystem I/O.
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    pub st_blksize: i32,
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    _pad2: i32,

    /// Number of 512B blocks allocated.
    #[cfg(not(any(target_arch = "x86", target_arch = "arm")))]
    pub st_blocks: i64,
    /// Number of 512B blocks allocated.
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    pub st_blocks: u64,

    /// Last access time, in seconds.
    pub st_atime: StatTime,
    /// Last access time, nanoseconds part.
    pub st_atime_nsec: StatTime,
    /// Last modification time, in seconds.
    pub st_mtime: StatTime,
    /// Last modification time, nanoseconds part.
    pub st_mtime_nsec: StatTime,
    /// Last status change time, in seconds.
    pub st_ctime: StatTime,
    /// Last status change time, nanoseconds part.
    pub st_ctime_nsec: StatTime,

    /// Inode number.
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    pub st_ino: u64,
    #[cfg(target_arch = "x86_64")]
    _unused: [i64; 3],
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    _unused: [u32; 2],
}

/// The type of the time fields of [`LinuxStat`] (seconds or nanoseconds).
#[cfg(not(miri))]
#[cfg(target_arch = "x86_64")]
type StatTime = u64;
/// The type of the time fields of [`LinuxStat`] (seconds or nanoseconds).
#[cfg(not(miri))]
#[cfg(any(target_arch = "x86", target_arch = "arm"))]
type StatTime = u32;
/// The type of the time fields of [`LinuxStat`] (seconds or nanoseconds).
#[cfg(not(miri))]
#[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
type StatTime = i64;

#[cfg(not(miri))]
#[rustfmt::skip]
impl LinuxStat {
    /// Returns the ID of the device containing the file.
    #[must_use]
    pub const fn dev(&self) -> u64 { self.st_dev }

    /// Returns the inode number.
    #[must_use]
    pub const fn ino(&self) -> u64 { self.st_ino }

    /// Returns the number of hard links.
    #[must_use]
    pub const fn nlink(&self) -> u64 { self.st_nlink as u64 }

    /// Returns the user ID of the owner.
    #[must_use]
    pub const fn uid(&self) -> u32 { self.st_uid }

    /// Returns the group ID of the owner.
    #[must_use]
    pub const fn gid(&self) -> u32 { self.st_gid }

    /// Returns the device ID of a special file.
    #[must_use]
    pub const fn rdev(&self) -> u64 { self.st_rdev }

    /// Returns the raw file mode.
    #[must_use]
    pub const fn mode(&self) -> c_uint { self.st_mode }

    /// Returns the Linux file type.
    #[must_use]
    pub const fn file_type(&self) -> LinuxFileType {
        match self.st_mode & LINUX_S_IFMT::TYPE_MASK {
            LINUX_S_IFMT::FILE => LinuxFileType::File,
            LINUX_S_IFMT::DIRECTORY => LinuxFileType::Directory,
            LINUX_S_IFMT::SYMLINK => LinuxFileType::Symlink,
            LINUX_S_IFMT::CHAR_DEVICE => LinuxFileType::CharDevice,
            LINUX_S_IFMT::BLOCK_DEVICE => LinuxFileType::BlockDevice,
            LINUX_S_IFMT::FIFO => LinuxFileType::Fifo,
            LINUX_S_IFMT::SOCKET => LinuxFileType::Socket,
            other => LinuxFileType::Unknown(other),
        }
    }

    /// Returns whether this is a regular file.
    #[must_use]
    pub const fn is_file(&self) -> bool { matches!(self.file_type(), LinuxFileType::File) }

    /// Returns whether this is a directory.
    #[must_use]
    pub const fn is_dir(&self) -> bool { matches!(self.file_type(), LinuxFileType::Directory) }

    /// Returns whether this is a symbolic link.
    #[must_use]
    pub const fn is_symlink(&self) -> bool { matches!(self.file_type(), LinuxFileType::Symlink) }

    /// Returns the Unix permission bits.
    #[must_use]
    pub const fn permissions(&self) -> u16 { (self.st_mode & 0o777) as u16 }

    /// Returns the Unix mode bits, including setuid, setgid, and sticky bits.
    #[must_use]
    pub const fn mode_bits(&self) -> u16 { (self.st_mode & 0o7777) as u16 }

    /// Returns the file size in bytes.
    #[must_use]
    pub const fn size(&self) -> i64 { self.st_size }

    /// Returns the file size as `usize`, or `None` if it does not fit.
    #[must_use]
    pub const fn size_usize(&self) -> Option<usize> {
        if self.st_size < 0 || self.st_size as u64 > usize::MAX as u64 { None }
        else { Some(self.st_size as usize) }
    }

    /// Returns the preferred block size for filesystem I/O.
    #[must_use]
    pub const fn block_size(&self) -> u32 { self.st_blksize as u32 }

    /// Returns the number of allocated 512-byte blocks.
    #[must_use]
    pub const fn blocks(&self) -> u64 { self.st_blocks as u64 }
}

// The total size alone doesn't distinguish swapped or resized fields.
// These offsets describe the Linux ABIs; other targets just reuse the layouts.
#[cfg(all(not(miri), target_os = "linux"))]
const _: () = {
    use core::mem::offset_of;
    #[cfg(target_arch = "x86_64")]
    {
        assert!(offset_of!(LinuxStat, st_nlink) == 16);
        assert!(offset_of!(LinuxStat, st_mode) == 24);
        assert!(offset_of!(LinuxStat, st_uid) == 28);
        assert!(offset_of!(LinuxStat, st_gid) == 32);
        assert!(offset_of!(LinuxStat, st_rdev) == 40);
        assert!(offset_of!(LinuxStat, st_size) == 48);
        assert!(offset_of!(LinuxStat, st_atime) == 72);
    }
    #[cfg(target_arch = "x86")]
    {
        assert!(offset_of!(LinuxStat, st_mode) == 16);
        assert!(offset_of!(LinuxStat, st_rdev) == 32);
        assert!(offset_of!(LinuxStat, st_size) == 44);
        assert!(offset_of!(LinuxStat, st_blocks) == 56);
        assert!(offset_of!(LinuxStat, st_ino) == 88);
    }
    #[cfg(target_arch = "arm")]
    {
        assert!(offset_of!(LinuxStat, st_mode) == 16);
        assert!(offset_of!(LinuxStat, st_rdev) == 32);
        assert!(offset_of!(LinuxStat, st_size) == 48);
        assert!(offset_of!(LinuxStat, st_blocks) == 64);
        assert!(offset_of!(LinuxStat, st_ino) == 96);
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm")))]
    {
        assert!(offset_of!(LinuxStat, st_mode) == 16);
        assert!(offset_of!(LinuxStat, st_nlink) == 20);
        assert!(offset_of!(LinuxStat, st_uid) == 24);
        assert!(offset_of!(LinuxStat, st_rdev) == 32);
        assert!(offset_of!(LinuxStat, st_size) == 48);
        assert!(offset_of!(LinuxStat, st_blksize) == 56);
        assert!(offset_of!(LinuxStat, st_blocks) == 64);
        assert!(offset_of!(LinuxStat, st_atime) == 72);
    }
};
