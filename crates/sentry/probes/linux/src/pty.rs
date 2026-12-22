//
//! Runtime checks of `LinuxPty`, `LinuxArgs` and `LinuxProcess`.
//
// It needs `/dev/ptmx`, `/dev/pts` and `/bin/sh`.

use crate::report::Report;
use devela::{Duration, TermOutputParser, TermScreen, TermScreenCell, TermSize, ext, pos};
use devela::{
    Linux, LinuxArgs, LinuxError, LinuxPollFd, LinuxProcess, LinuxPty, LinuxResult, LinuxSignal,
    LinuxTermios,
};

const ENOENT: isize = 2;
const ESRCH: isize = 3;

/// Runs every check, recording the results in `s`.
pub fn run(s: &mut Report) {
    s.section(b"programs in a pseudoterminal");
    if let Err(err) = checks(s) {
        let n = if let LinuxError::Sys(n) = err { n } else { 0 };
        s.check(b"unexpected error", n, false);
    }
}

fn size(rows: u16, cols: u16) -> TermSize {
    TermSize::new((rows, cols), (0, 0))
}

fn sh(pty: &LinuxPty, script: &core::ffi::CStr) -> LinuxResult<LinuxProcess> {
    let args = LinuxArgs::<3>::from_slice(&[c"sh", c"-c", script])?;
    let mut env = LinuxArgs::<2>::new();
    env.push_block(b"DEVELA=6\0A=1\0")?;
    env.set_var(c"DEVELA=7")?;
    pty.spawn(c"/bin/sh", &args, &env)
}

/// Reads until `buf` ends with `end`, or until the programs close the terminal.
fn read_until<'a>(pty: &mut LinuxPty, buf: &'a mut [u8], end: &[u8]) -> LinuxResult<&'a [u8]> {
    let mut len = 0;
    while !buf[..len].ends_with(end) {
        match pty.read_raw(&mut buf[len..])? {
            0 => break,
            n => len += n,
        }
    }
    Ok(&buf[..len])
}

fn checks(s: &mut Report) -> LinuxResult<()> {
    let mut buf = [0; 256];
    let mut pty = LinuxPty::open(size(30, 100))?;
    s.check(b"pty size", pty.size()?.cols as isize, pty.size()? == size(30, 100));
    pty.set_size(size(40, 120))?;
    let terminal = pty.open_terminal()?;
    let new = LinuxTermios::read_window_size_fd(terminal.as_raw())?;
    s.check(b"resized from the other side", new.cols as isize, new == size(40, 120));
    drop(terminal);

    // Input, output, arguments, environment, controlling terminal and exit code.
    let script = c"[ -t 0 ] && [ -t 2 ] && echo ready >/dev/tty; read x; echo \"<$x $DEVELA>\"";
    let mut child = sh(&pty, script)?;
    let out = read_until(&mut pty, &mut buf, b"ready\r\n")?;
    s.check(b"program prints to /dev/tty", out.len() as isize, out == b"ready\r\n");
    s.check(b"program is running", child.pid() as isize, child.try_wait()?.is_none());
    pty.write_all_raw(b"hey\n")?;
    let out = read_until(&mut pty, &mut buf, b"\0")?;
    s.check(b"program reads and prints", out.len() as isize, out == b"hey\r\n<hey 7>\r\n");
    let status = child.wait()?;
    s.check(b"exited successfully", status.as_raw() as isize, status.is_success());
    s.check(b"remembered status", 0, child.try_wait()? == Some(status));
    let r = child.signal(LinuxSignal::SIGTERM);
    s.check(b"signal after waiting", 0, r == Err(LinuxError::Sys(ESRCH)));

    let status = sh(&pty, c"exit 3")?.wait()?;
    s.check(b"exit code", status.as_raw() as isize, status.exit_code() == Some(3));

    // The same terminal runs another program. Ctrl-C interrupts it.
    let mut child = sh(&pty, c"echo ready; read x; exit 4")?;
    let _ = read_until(&mut pty, &mut buf, b"ready\r\n")?;
    pty.write_all_raw(b"\x03")?;
    let status = child.wait()?;
    s.check(b"Ctrl-C", status.as_raw() as isize, status.kill_signal() == Some(2));

    // A virtual screen shows what a program prints, and answers it.
    let mut other = LinuxPty::open(size(3, 8))?;
    let mut fds = [LinuxPollFd::new(other.as_raw(), LinuxPollFd::IN)];
    let ready = Linux::poll_fds(&mut fds, Some(Duration::from_millis(1)))?;
    s.check(b"nothing to read", ready as isize, ready == 0 && !fds[0].returned(LinuxPollFd::IN));
    let mut child = sh(&other, c"printf '\\033[2;3Hhey\\033[6n'; read x; [ ${#x} = 5 ]")?;
    let ready = Linux::poll_fds(&mut fds, None)?;
    s.check(b"something to read", ready as isize, ready == 1 && fds[0].returned(LinuxPollFd::IN));
    let mut parser = TermOutputParser::<16>::new();
    let cells = [TermScreenCell::<char>::BLANK; 8 * 3];
    if let Ok(mut screen) = TermScreen::new(cells, cells, ext!(8, 3)) {
        while screen.replies().is_empty() {
            let n = other.read_raw(&mut buf)?;
            screen.feed(&mut parser, &buf[..n]);
        }
        s.check(b"screen cursor", screen.cursor().dim[0] as isize, screen.cursor() == pos!(5, 1));
        let shown = screen.grid().get_xy(2, 1).is_some_and(|cell| *cell.value() == 'h');
        s.check(b"screen text", 0, shown);
        other.write_all_raw(&screen.replies()[1..])?; // without ESC, to read it as a line
        other.write_all_raw(b"\n")?;
    }
    let status = child.wait()?;
    s.check(b"program reads the reply", status.as_raw() as isize, status.is_success());

    // Closing the terminal hangs up on it.
    let mut child = sh(&pty, c"echo again; read x; exit 4")?;
    let _ = read_until(&mut pty, &mut buf, b"again\r\n")?;
    drop(pty);
    let status = child.wait()?;
    s.check(b"hang up", status.as_raw() as isize, status.kill_signal() == Some(1));

    let pty = LinuxPty::open(size(1, 1))?;
    let (args, env) = (LinuxArgs::<0>::new(), LinuxArgs::<0>::new());
    let r = pty.spawn(c"/nonexistent/devela", &args, &env);
    s.check(b"spawn(missing)", 0, matches!(r, Err(LinuxError::Sys(n)) if n == ENOENT));
    drop(pty);

    // With the standard input closed, new descriptors take its place.
    let stdin = Linux::dup_fd(0);
    let _ = Linux::close_fd(0);
    let mut pty = LinuxPty::open(size(1, 1))?;
    s.check(b"pty as descriptor 0", pty.as_raw() as isize, pty.as_raw() == 0);
    let mut child = sh(&pty, c"[ -t 0 ] && [ -t 1 ] && [ -t 2 ] && echo hey")?;
    let out = read_until(&mut pty, &mut buf, b"\0")?;
    s.check(b"program prints", out.len() as isize, out == b"hey\r\n");
    let status = child.wait()?;
    s.check(b"program has a terminal", status.as_raw() as isize, status.is_success());
    drop(pty);
    if let Ok(stdin) = stdin {
        // SAFETY: descriptor 0 is closed.
        let _ = unsafe { Linux::sys_dup2(stdin.as_raw(), 0) };
    }
    Ok(())
}
