//
//! Defines constants for shared documentation for linux syscalls.
//

// _DOC_SYS_PIPE in aarch64,riscv64
#![allow(unused_imports, unused_macros)]

crate::CONST! { pub(super),

/* File descriptors */// read, write, open, close, lseek, dup, dup2, fcntl

_DOC_SYS_READ = r#"Performs a [read] syscall.

Reads up to `count` bytes from file descriptor `fd` into `buf`.

This is a low-level ABI wrapper. Prefer [`Linux::read_fd`] for normal use.

[read]: https://www.man7.org/linux/man-pages/man2/read.2.html

# Safety
- `fd` must be a valid open file descriptor.
- `buf` must be valid for writes of `count` bytes.
- `buf` must remain valid for the duration of the syscall.
- The caller must handle partial reads, `EINTR`, `EAGAIN`, and end-of-file.
"#;

_DOC_SYS_WRITE = r#"Performs a [write] syscall.

Writes up to `count` bytes from `buf` into file descriptor `fd`.

If a write is interrupted by a signal handler before any bytes are written, then
the call fails with `EINTR`. If it is interrupted after at least one byte has
been written, the call succeeds and returns the number of bytes written.

This is a low-level ABI wrapper. Prefer [`Linux::write_fd`] or
[`Linux::write_fd_all`] for normal use.

[write]: https://www.man7.org/linux/man-pages/man2/write.2.html

# Safety
- `fd` must be a valid open file descriptor.
- `buf` must be valid for reads of `count` bytes.
- `buf` must remain valid for the duration of the syscall.
- The caller must handle partial writes, `EINTR`, `EAGAIN`, and zero progress.
"#;

_DOC_SYS_OPEN = r#"Performs an [open] syscall.

Opens the file specified by `path` with the given `flags` and `mode`.

This is a low-level ABI wrapper. Prefer [`Linux::open_fd`] for normal use.

[open]: https://www.man7.org/linux/man-pages/man2/open.2.html

# Safety
- `path` must point to a valid null-terminated string.
- `flags` and `mode` must be valid for the target path and operation.
- On success, the returned descriptor is owned by the caller and must be closed.
"#;

_DOC_SYS_OPENAT = r#"Performs an [openat] syscall.

Opens the file specified by `path` relative to the directory file descriptor
`dirfd`, using the given `flags` and `mode`.

This is a low-level ABI wrapper. Prefer [`Linux::open_fd_at`] for normal use.

[openat]: https://www.man7.org/linux/man-pages/man2/openat.2.html

# Safety
- `path` must point to a valid null-terminated string.
- `dirfd` must be valid when `path` is relative, unless it uses the current
  working directory sentinel.
- `flags` and `mode` must be valid for the target path and operation.
- On success, the returned descriptor is owned by the caller and must be closed.
"#;

_DOC_SYS_CLOSE = r#"Performs a [close] syscall.

Closes the file descriptor `fd`.

This is a low-level ABI wrapper. Prefer [`Linux::close_fd`] for normal use.

[close]: https://www.man7.org/linux/man-pages/man2/close.2.html

# Safety
- `fd` must be a valid open file descriptor.
- No further operation may use `fd` after it is closed.
- The caller must not retry `close` blindly after an error, because the
  descriptor may already have been released and reused.
"#;

_DOC_SYS_LSEEK = r#"Performs an [lseek] syscall.

Repositions the file offset for `fd` according to `whence`.

This is a low-level ABI wrapper. Prefer a typed seek wrapper when available.

[lseek]: https://www.man7.org/linux/man-pages/man2/lseek.2.html

# Safety
- `fd` must be a valid open file descriptor.
- `fd` must refer to a seekable object.
- `whence` must be a valid Linux seek mode.
- `offset` must be valid for the selected seek mode.
- The caller must handle invalid offsets, sparse-file holes, and non-seekable
  descriptors.
"#;

_DOC_SYS_DUP = r#"Performs a [dup] syscall.

Duplicates file descriptor `oldfd` to the lowest-numbered available descriptor.

This is a low-level ABI wrapper. Prefer a typed descriptor-cloning wrapper when
available.

[dup]: https://www.man7.org/linux/man-pages/man2/dup.2.html

# Safety
- `oldfd` must be a valid open file descriptor.
- On success, the returned descriptor is owned by the caller and must be closed.
- The duplicated descriptor shares the same open file description, including
  file offset and file status flags.
"#;

_DOC_SYS_DUP2 = r#"Performs a [dup2] syscall.

Duplicates `oldfd` to the descriptor number `newfd`, closing `newfd` first if it
is already open.

This is a low-level ABI wrapper. Use only when exact descriptor-number control
is required.

[dup2]: https://www.man7.org/linux/man-pages/man2/dup2.2.html

# Safety
- `oldfd` must be a valid open file descriptor.
- `newfd` must be either a valid descriptor number or equal to `oldfd`.
- If `newfd` is open and differs from `oldfd`, it may be closed by this call.
- On success, `newfd` becomes an owned duplicate that must eventually be closed,
  unless ownership is deliberately transferred elsewhere.
"#;

_DOC_SYS_FCNTL = r#"Performs a [fcntl] syscall.

Manipulates file descriptor properties such as duplication, flags, and locks.

This is a low-level ABI wrapper. Prefer a typed fd-state wrapper when available.

[fcntl]: https://www.man7.org/linux/man-pages/man2/fcntl.2.html

# Safety
- `fd` must be a valid open file descriptor.
- `cmd` must be a valid Linux `fcntl` command.
- `arg` must have the representation expected by `cmd`.
- Locking commands require process-wide coordination to avoid races and
  deadlocks.
"#;

_DOC_SYS_PPOLL = r#"Performs a [ppoll] syscall.

Waits for events on any of the `nfds` descriptors in `fds`, until `timeout`
elapses or a signal handler interrupts it. A null `timeout` waits indefinitely.

Returns the number of descriptors with returned events, or 0 on a timeout.

Unlike the libc function, the kernel writes the remaining time in `timeout`.
A non-null `sigmask` replaces the signal mask during the wait.

Uses `ppoll_time64` on 32-bit targets,
falling back to `ppoll` on Linux before 5.1.

[ppoll]: https://www.man7.org/linux/man-pages/man2/ppoll.2.html

# Safety
- `fds` must be valid for reads and writes of `nfds` elements.
- `timeout` must be null or valid for reads and writes of one `LinuxTimespec`.
- `sigmask` must be null or point to a valid `LinuxSigset`.
- `sigsetsize` must be `LinuxSigset::size()` if `sigmask` is not null.
- Every pointer must remain valid for the duration of the syscall.
"#;

/* Filesystem */// stat, fstat, getdents

_DOC_SYS_STAT = r#"Performs a [stat] syscall.

Gets file status for `path` into `statbuf`, following symbolic links.

Uses `stat64` on x86 and ARM, `newfstatat` on AArch64 and RISC-V RV64,
and `statx` on RISC-V RV32, converted to a `LinuxStat`.

[stat]: https://www.man7.org/linux/man-pages/man2/stat.2.html

# Safety
- `path` must point to a valid null-terminated string.
- `statbuf` must be valid for writes of one `LinuxStat`.
- `statbuf` must have the alignment required by `LinuxStat`.
"#;

_DOC_SYS_FSTAT = r#"Performs an [fstat] syscall.

Gets file status for open descriptor `fd` into `statbuf`.

Uses `fstat64` on x86 and ARM, and `statx` on RISC-V RV32,
converted to a `LinuxStat`.

[fstat]: https://www.man7.org/linux/man-pages/man2/fstat.2.html

# Safety
- `fd` must be a valid open file descriptor.
- `statbuf` must be valid for writes of one `LinuxStat`.
- `statbuf` must have the alignment required by `LinuxStat`.
"#;

_DOC_SYS_GETDENTS = r#"Performs a [getdents] syscall.

Reads directory entries from directory descriptor `fd` into `dirp`,
as `linux_dirent64` records on every architecture (`getdents64`).

[getdents]: https://www.man7.org/linux/man-pages/man2/getdents.2.html

# Safety
- `fd` must be a valid open directory file descriptor.
- `dirp` must be valid for writes of `count` bytes.
- `dirp` must remain valid for the duration of the syscall.
- The caller must parse the returned variable-length directory records according
  to the Linux ABI.
"#;


/* Device and special I/O */// ioctl

_DOC_SYS_IOCTL = r#"Performs an [ioctl] syscall.

Performs a generic I/O control operation on the given file descriptor.

The operation to perform and the data to use are determined by `request` and
`argp`.

[ioctl]: https://www.man7.org/linux/man-pages/man2/ioctl.2.html

# Safety
- `fd` must be a valid open file descriptor for the target device or object.
- `request` must be valid for that descriptor.
- `argp` must be null or point to the exact data layout expected by `request`.
- The pointed-to data must remain valid for the duration of the syscall.
- The caller must uphold any device-specific aliasing, initialization, and
  lifetime requirements.
"#;


/* IPC */// pipe, pipe2

_DOC_SYS_PIPE = r#"Performs a [pipe] syscall.

Creates a unidirectional pipe. The first descriptor is the read end and the
second descriptor is the write end.

[pipe]: https://www.man7.org/linux/man-pages/man2/pipe.2.html

# Safety
- `pipefd` must be valid for writes of two `c_int` values.
- On success, both returned descriptors are owned by the caller and must be
  closed.
- The caller must avoid leaking either end if later initialization fails.
"#;

_DOC_SYS_PIPE2 = r#"Performs a [pipe2] syscall.

Creates a pipe with Linux pipe flags.

This is a low-level ABI wrapper. Prefer a typed pipe wrapper when available.

[pipe2]: https://www.man7.org/linux/man-pages/man2/pipe2.2.html

# Safety
- `pipefd` must be valid for writes of two `c_int` values.
- `flags` must contain only flags accepted by `pipe2`.
- On success, both returned descriptors are owned by the caller and must be
  closed.
- The caller must avoid leaking either end if later initialization fails.
"#;


/* Sockets */// socket, connect, sendto, recvfrom

_DOC_SYS_SOCKET = r#"Performs a [socket] syscall.

Returns a new file descriptor, or a negative error.

[socket]: https://www.man7.org/linux/man-pages/man2/socket.2.html

# Safety
This syscall has no pointer preconditions. The caller owns the returned descriptor.
"#;

_DOC_SYS_CONNECT = r#"Performs a [connect] syscall.

[connect]: https://www.man7.org/linux/man-pages/man2/connect.2.html

# Safety
- `fd` must be a socket.
- `address` must be valid for reading `len` bytes, and hold an address of its family.
"#;

_DOC_SYS_SENDTO = r#"Performs a [sendto] syscall.

[sendto]: https://www.man7.org/linux/man-pages/man2/sendto.2.html

# Safety
- `buf` must be valid for reading `count` bytes.
- `address` must be null, or valid for reading `len` bytes.
"#;

_DOC_SYS_RECVFROM = r#"Performs a [recvfrom] syscall.

[recvfrom]: https://www.man7.org/linux/man-pages/man2/recvfrom.2.html

# Safety
- `buf` must be valid for writing `count` bytes.
- `address` and `len` must both be null, or valid for writing the sender's address.
"#;

/* Process control */// exit, getpid, getrandom

_DOC_SYS_EXIT = r#"Performs an [exit] syscall.

Ends the calling thread with an exit status. The other threads keep running.
See [`sys_exit_group`][Self::sys_exit_group] to end the whole process.

[exit]: https://www.man7.org/linux/man-pages/man2/exit.2.html

# Safety
- This syscall does not return.
- Destructors, buffered I/O flushing, thread cleanup, and normal Rust unwinding
  will not run.
- Nothing must rely on the thread finishing normally, like a lock that it holds,
  other threads that wait to join it, or a library that manages it.
"#;

_DOC_SYS_EXIT_GROUP = r#"Performs an [exit_group] syscall.

Ends the process with an exit status, with all of its threads.

[exit_group]: https://www.man7.org/linux/man-pages/man2/exit_group.2.html

# Safety
- This syscall does not return.
- Destructors, buffered I/O flushing, the handlers of `atexit`, and normal Rust
  unwinding will not run.
- The caller must ensure immediate process termination is acceptable.
"#;

_DOC_SYS_GETPID = r#"Performs a [getpid] syscall.

Returns the process identifier of the calling process.

[getpid]: https://www.man7.org/linux/man-pages/man2/getpid.2.html

# Safety
This syscall has no pointer, ownership, or memory-safety preconditions.
It is marked unsafe only because it uses the raw syscall interface.
"#;

_DOC_SYS_FORK = r#"Creates a child process, through a [clone] syscall.

Returns the child's process identifier in the parent, and 0 in the child, which
continues from the same point with a copy of the memory and the file descriptors.

There's no wrapper for `clone` itself, since a child with another stack can't
return from a function.

[clone]: https://www.man7.org/linux/man-pages/man2/clone.2.html

# Safety
- The child only has the calling thread. If there were others, the locks they
  held stay locked, so it must only call async-signal-safe functions until it
  calls [`sys_execve`][Self::sys_execve] or [`sys_exit`][Self::sys_exit].
- It doesn't run the handlers of `pthread_atfork`, nor updates the state of libc.
- Owned resources exist in both processes, which must agree on who releases them.
"#;

_DOC_SYS_EXECVE = r#"Performs an [execve] syscall.

Replaces the current program with the one in `path`, called with the arguments
in `argv` and the environment in `envp`. It only returns if it fails.

Descriptors without the close-on-exec flag stay open in the new program.

[execve]: https://www.man7.org/linux/man-pages/man2/execve.2.html

# Safety
- `path` must point to a valid null-terminated string.
- `argv` and `envp` must point to null-terminated arrays of pointers
  to valid null-terminated strings.
"#;

_DOC_SYS_WAIT4 = r#"Performs a [wait4] syscall.

Waits for a child process to change state, and stores how in `status`.

- `pid` is a child, or `-1` for any of them, `0` for any in the process group
  of the caller, or `-group` for any in the given process group.
- `options` can combine `WNOHANG` (1), `WUNTRACED` (2) and `WCONTINUED` (8).

Returns the identifier of the child, or 0 if none changed state with `WNOHANG`.

Uses `waitid` on RISC-V RV32, where a `pid` of `0` needs Linux 5.4.

[wait4]: https://www.man7.org/linux/man-pages/man2/wait4.2.html

# Safety
- `status` must be null or valid for writes of one `c_int`.
- `rusage` must be null or valid for writes of one Linux `rusage` structure
  (18 machine words).
- The caller must handle `EINTR`.
"#;

_DOC_SYS_KILL = r#"Performs a [kill] syscall.

Sends the signal `sig` to a process, or to a process group.

- `pid` is a process, or `0` for the process group of the caller, `-1` for every
  process it can signal, or `-group` for the given process group.
- A `sig` of 0 sends nothing, and only checks that it could be sent.

[kill]: https://www.man7.org/linux/man-pages/man2/kill.2.html

# Safety
- The signal can end or stop any of the processes it's sent to, or run their
  handlers, including those of the caller.
- `pid` must still identify the intended process: identifiers are reused after
  a process has been waited for.
"#;

_DOC_SYS_SETSID = r#"Performs a [setsid] syscall.

Starts a new session and process group led by the calling process, without a
controlling terminal, and returns its identifier.

Fails with `EPERM` if the process already leads a process group.

[setsid]: https://www.man7.org/linux/man-pages/man2/setsid.2.html

# Safety
This syscall has no pointer, ownership, or memory-safety preconditions.
It is marked unsafe only because it uses the raw syscall interface.
"#;

_DOC_SYS_GETRANDOM = r#"Performs a [getrandom] syscall.

Obtains random bytes from the kernel random source.

[getrandom]: https://www.man7.org/linux/man-pages/man2/getrandom.2.html

# Flags

- `GRND_RANDOM` = 0x001

  Use the `/dev/random` source instead of the `/dev/urandom` source.

- `GRND_NONBLOCK` = 0x002

  Return immediately if no data is available.

- `GRND_INSECURE` = 0x0004

  Write random data that may not be cryptographically secure.

# Safety
- `buf` must be valid for writes of `buflen` bytes.
- `buf` must remain valid for the duration of the syscall.
- `flags` must contain only flags accepted by `getrandom`.
- The caller must handle short reads, blocking behavior, and retry policy.
"#;


/* Timing and signal handling */// clock_[getres|gettime|…], nanosleep, rt_sigaction

_DOC_SYS_CLOCK_GETRES = r#"Performs a [clock_getres] syscall.

Finds the resolution of `clock_id` and stores it in `tp`.

Uses `clock_getres_time64` on 32-bit targets,
falling back to `clock_getres` on Linux before 5.1.

[clock_getres]: https://www.man7.org/linux/man-pages/man2/clock_getres.2.html

# Safety
- `tp` must be null or valid for writes of one `LinuxTimespec`.
- If non-null, `tp` must have the alignment required by `LinuxTimespec`.
- `clock_id` must be valid for Linux.
"#;

_DOC_SYS_CLOCK_GETTIME = r#"Performs a [clock_gettime] syscall.

Retrieves the time of `clock_id` and stores it in `tp`.

Uses `clock_gettime64` on 32-bit targets,
falling back to `clock_gettime` on Linux before 5.1.

[clock_gettime]: https://www.man7.org/linux/man-pages/man2/clock_gettime.2.html

# Safety
- `tp` must be valid for writes of one `LinuxTimespec`.
- `tp` must have the alignment required by `LinuxTimespec`.
- `clock_id` must be valid for Linux.
"#;

_DOC_SYS_NANOSLEEP = r#"Performs a [nanosleep] syscall.

Suspends execution of the calling thread.

The suspension lasts until the requested interval elapses or a signal interrupts
the sleep. If interrupted and `rem` is non-null, the remaining time is written
there.

On 32-bit targets it's a relative `clock_nanosleep_time64` on the monotonic clock,
which is what the kernel's `nanosleep` does,
falling back to `nanosleep` on Linux before 5.1.

[nanosleep]: https://www.man7.org/linux/man-pages/man2/nanosleep.2.html

# Safety
- `req` must point to a valid `LinuxTimespec`.
- `rem` must be null or valid for writes of one `LinuxTimespec`.
- Both pointers must remain valid for the duration of the syscall.
- `req` must represent a valid nonnegative sleep duration.
"#;

_DOC_SYS_RT_SIGACTION = r#"Performs an [rt_sigaction] syscall.

Examines or changes a signal action.

[rt_sigaction]: https://man7.org/linux/man-pages/man2/rt_sigaction.2.html

# Safety
- `signum` must identify a signal whose action may be inspected or changed.
- `act` must be null or point to a valid Linux signal-action structure.
- `oldact` must be null or valid for writes of one Linux signal-action
  structure.
- `sigsetsize` must match the kernel ABI expected for the target architecture.
- The installed handler, mask, and flags must obey signal-safety requirements.
"#;

}
