//
//! Defines the [`Linux`] namespace.
//

#[doc = crate::_tags!(linux namespace)]
/// Linux-related operations.
#[doc = crate::_doc_meta!{
    location("sys/os/linux", struct Linux),
    test_size_of2(Linux = 0 align 1),
}]
/// # Features
/// All the methods depend on the features `linux` and `unsafe_syscall`.
///
/// # Methods
/// - [in](#stdin-related-methods)
/// - [out](#stdout-related-methods)
/// - [file](#file-descriptor-related-methods)
/// - [term](#terminal-related-methods)
/// - [thread](#thread-related-methods)
/// - [time](#time-related-methods)
/// - [signal](#signal-handling)
/// - [random](#randomness-related-methods)
/// - syscalls:
///   - [raw entry](#syscalls-raw-entry)
///   - [file-descriptors](#syscalls-file-descriptors)
///   - [filesystem](#syscalls-filesystem)
///   - [device and special I/O](#syscalls-device-and-special-io)
///   - [IPC](#syscalls-ipc)
///   - [process control](#syscalls-process-control)
///   - [signal handling](#syscalls-signal-handling)
///   - [timing handling](#syscalls-time-handling)
#[derive(Debug)]
pub struct Linux;
