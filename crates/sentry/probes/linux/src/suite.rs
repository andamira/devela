//
//! Raw syscall ABI checks.
//!
//! Each check uses a syscall whose kernel implementation validates the
//! argument under test, and calls it twice: once with a valid value, which
//! must succeed, and once with an invalid value, which must fail with a
//! known errno. Passing both proves that this argument reaches the kernel in
//! the right register, for that arity.
//!
//! The suite expects a `super::sc` module providing `syscall0..syscall6`
//! with the signatures of `Linux::syscall0..6`, and the syscall numbers
//! used below.
//

use super::sc::{self, *};
use core::hint::black_box;

const EBADF: isize = 9;
const EINVAL: isize = 22;
const ESRCH: isize = 3;
const EFAULT: isize = 14;
const EAGAIN: isize = 11;

const SIGUSR1: usize = 10;
const SIGSET_SIZE: usize = 8; // _NSIG / 8 on every supported architecture
const PR_GET_NO_NEW_PRIVS: usize = 39;
const FUTEX_CMP_REQUEUE_PRIVATE: usize = 4 | 128;
const GRND_INVALID_FLAG: usize = 0x100;

/// Runs every check, logging one line per check through `log`.
///
/// Returns the number of failed checks.
pub fn run(log: fn(&[u8])) -> u32 {
    let mut s = Suite { log, failed: 0 };
    // SAFETY: each call follows its syscall's contract; pointers are valid
    // or deliberately invalid but never dereferenced by a successful call.
    unsafe {
        let pid = sc::syscall0(GETPID);
        s.check(b"syscall0 getpid", pid, pid > 0);

        let r = sc::syscall1(CLOSE, -1_isize as usize);
        s.check(b"syscall1 close(-1)", r, r == -EBADF);

        let r = sc::syscall2(KILL, pid as usize, 0);
        s.check(b"syscall2 kill(self, 0)", r, r == 0);
        let r = sc::syscall2(KILL, pid as usize, 1000);
        s.check(b"syscall2 kill(self, 1000) a2", r, r == -EINVAL);
        let r = sc::syscall2(KILL, 0x3fff_fff0, 0);
        s.check(b"syscall2 kill(unused pid, 0) a1", r, r == -ESRCH);

        let mut buf = [0u8; 16];
        let p = buf.as_mut_ptr() as usize;
        let r = sc::syscall3(GETRANDOM, p, 5, 0);
        s.check(b"syscall3 getrandom(5) a2", r, r == 5);
        let r = sc::syscall3(GETRANDOM, p, 16, GRND_INVALID_FLAG);
        s.check(b"syscall3 getrandom(bad flags) a3", r, r == -EINVAL);

        let r = sc::syscall4(RT_SIGACTION, SIGUSR1, 0, 0, SIGSET_SIZE);
        s.check(b"syscall4 rt_sigaction", r, r == 0);
        let r = sc::syscall4(RT_SIGACTION, SIGUSR1, 0, 0, SIGSET_SIZE - 1);
        s.check(b"syscall4 rt_sigaction(bad size) a4", r, r == -EINVAL);
        let r = sc::syscall4(RT_SIGACTION, SIGUSR1, 1, 0, SIGSET_SIZE);
        s.check(b"syscall4 rt_sigaction(bad act) a2", r, r == -EFAULT);

        // prctl(PR_GET_NO_NEW_PRIVS) requires arguments 2..=5 to be zero.
        let ok = |r: isize| r == 0 || r == 1;
        let n = PR_GET_NO_NEW_PRIVS;
        let r = sc::syscall5(PRCTL, n, 0, 0, 0, 0);
        s.check(b"syscall5 prctl", r, ok(r));
        let r = sc::syscall5(PRCTL, n, 1, 0, 0, 0);
        s.check(b"syscall5 prctl a2", r, r == -EINVAL);
        let r = sc::syscall5(PRCTL, n, 0, 1, 0, 0);
        s.check(b"syscall5 prctl a3", r, r == -EINVAL);
        let r = sc::syscall5(PRCTL, n, 0, 0, 1, 0);
        s.check(b"syscall5 prctl a4", r, r == -EINVAL);
        let r = sc::syscall5(PRCTL, n, 0, 0, 0, 1);
        s.check(b"syscall5 prctl a5", r, r == -EINVAL);

        // prctl ignores a 6th argument, so this checks 2..=5 for 6-arg calls.
        let r = sc::syscall6(PRCTL, n, 0, 0, 0, 0, usize::MAX);
        s.check(b"syscall6 prctl", r, ok(r));
        let r = sc::syscall6(PRCTL, n, 0, 0, 0, 1, 0);
        s.check(b"syscall6 prctl a5", r, r == -EINVAL);
        let r = sc::syscall6(PRCTL, n, 0, 0, 1, 0, 0);
        s.check(b"syscall6 prctl a4", r, r == -EINVAL);

        // FUTEX_CMP_REQUEUE compares the futex word with the 6th argument,
        // and fails with EAGAIN when they differ. (qemu-user doesn't emulate
        // every futex operation; it has long supported this one.)
        let word = black_box(7u32);
        let other = black_box(0u32);
        let (w, o) = (&raw const word as usize, &raw const other as usize);
        let op = FUTEX_CMP_REQUEUE_PRIVATE;
        let r = sc::syscall6(FUTEX, w, op, 1, 0, o, 7);
        s.check(b"syscall6 futex cmp_requeue", r, r == 0);
        let r = sc::syscall6(FUTEX, w, op, 1, 0, o, 8);
        s.check(b"syscall6 futex cmp_requeue(mismatch) a6", r, r == -EAGAIN);

        // Values live across a syscall must survive it: catches registers
        // that the asm overwrites without declaring them.
        let r = pressure(pid);
        s.check(b"live values across syscalls", r, r == 0);
    }
    s.failed
}

/// Returns 0 if values kept live across syscalls are preserved.
///
/// Twelve values stay live in registers across a loop of syscalls.
/// The same sequence is then recomputed from an opaque copy of the inputs,
/// which the optimizer can't fold into the first result.
#[inline(never)]
fn pressure(pid: isize) -> isize {
    let base = pid as usize;
    let v = black_box([
        base ^ 0x11,
        base ^ 0x22,
        base ^ 0x33,
        base ^ 0x44,
        base ^ 0x55,
        base ^ 0x66,
        base ^ 0x77,
        base ^ 0x88,
        base ^ 0x99,
        base ^ 0xaa,
        base ^ 0xbb,
        base ^ 0xcc,
    ]);
    let mut x = v;
    let mut sum = 0usize;
    for i in 0..8usize {
        // SAFETY: getpid takes no arguments and has no side effects.
        let p = unsafe { sc::syscall0(GETPID) } as usize;
        // SAFETY: prctl(PR_GET_NO_NEW_PRIVS, 0, 0, 0, 0) only reads a flag.
        let q = unsafe { sc::syscall5(PRCTL, PR_GET_NO_NEW_PRIVS, 0, 0, 0, 0) } as usize;
        sum = sum.wrapping_add(p ^ i).wrapping_add(q);
        step(&mut x, i);
    }
    // SAFETY: as above.
    let q = unsafe { sc::syscall5(PRCTL, PR_GET_NO_NEW_PRIVS, 0, 0, 0, 0) } as usize;
    let mut y = black_box(v);
    let mut expected = 0usize;
    for i in 0..8usize {
        expected = expected.wrapping_add(base ^ i).wrapping_add(q);
        step(&mut y, i);
    }
    let mut diff = (sum != expected) as isize;
    let mut i = 0;
    while i < x.len() {
        diff |= (x[i] != y[i]) as isize;
        i += 1;
    }
    diff
}
#[inline(always)]
fn step(x: &mut [usize; 12], i: usize) {
    let t = x[0];
    let mut j = 0;
    while j < 11 {
        x[j] = x[j + 1].rotate_left(j as u32 + 1) ^ i;
        j += 1;
    }
    x[11] = t.wrapping_mul(0x9e37_79b9) ^ i;
}

struct Suite {
    log: fn(&[u8]),
    failed: u32,
}
impl Suite {
    fn check(&mut self, name: &[u8], result: isize, pass: bool) {
        if !pass {
            self.failed += 1;
        }
        (self.log)(if pass { b"ok    " } else { b"FAIL  " });
        (self.log)(name);
        (self.log)(b" = ");
        let mut buf = [0u8; 24];
        (self.log)(fmt_isize(result, &mut buf));
        (self.log)(b"\n");
    }
}

fn fmt_isize(n: isize, buf: &mut [u8; 24]) -> &[u8] {
    let mut i = buf.len();
    let mut u = n.unsigned_abs();
    loop {
        i -= 1;
        buf[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if n < 0 {
        i -= 1;
        buf[i] = b'-';
    }
    &buf[i..]
}
