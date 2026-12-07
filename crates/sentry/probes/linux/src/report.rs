//
//! Check results, shared by the suites.
//!
//! A check either passes or fails. A check can also carry a known issue on
//! some targets: there a failure is reported as `xfail` and doesn't fail the
//! run, while a pass is reported as `XPASS`, meaning the issue may be fixed
//! and its mark can be removed.
//

/// Prints check results and counts them.
pub struct Report {
    log: fn(&[u8]),
    /// Checks that passed.
    pub passed: u32,
    /// Checks that failed without a known issue.
    pub failed: u32,
    /// Checks that failed with a known issue on this target.
    pub xfailed: u32,
    /// Checks with a known issue on this target that passed anyway.
    pub xpassed: u32,
}

impl Report {
    /// Returns an empty report that prints through `log`.
    pub const fn new(log: fn(&[u8])) -> Self {
        Self { log, passed: 0, failed: 0, xfailed: 0, xpassed: 0 }
    }

    /// Prints raw bytes.
    pub fn log(&self, bytes: &[u8]) {
        (self.log)(bytes);
    }

    /// Prints a section header.
    pub fn section(&self, title: &[u8]) {
        self.log(b"\n== ");
        self.log(title);
        self.log(b" ==\n");
    }

    /// Records a check expected to pass on every target.
    pub fn check(&mut self, name: &[u8], result: isize, pass: bool) {
        self.known(name, result as i64, pass, false, b"");
    }

    /// Records a check that has a known `issue` on the targets where `known` is true.
    pub fn known(&mut self, name: &[u8], result: i64, pass: bool, known: bool, issue: &[u8]) {
        let tag: &[u8] = match (pass, known) {
            (true, false) => {
                self.passed += 1;
                b"ok    "
            }
            (false, false) => {
                self.failed += 1;
                b"FAIL  "
            }
            (false, true) => {
                self.xfailed += 1;
                b"xfail "
            }
            (true, true) => {
                self.xpassed += 1;
                b"XPASS "
            }
        };
        self.log(tag);
        self.log(name);
        self.log(b" = ");
        let mut buf = [0u8; 24];
        self.log(fmt_i64(result, &mut buf));
        if known {
            self.log(b"  [known: ");
            self.log(issue);
            self.log(b"]");
        }
        self.log(b"\n");
    }

    /// Prints the totals.
    pub fn summary(&self) {
        let mut buf = [0u8; 24];
        self.log(b"\npassed ");
        self.log(fmt_i64(self.passed.into(), &mut buf));
        self.log(b", failed ");
        self.log(fmt_i64(self.failed.into(), &mut buf));
        self.log(b", xfail ");
        self.log(fmt_i64(self.xfailed.into(), &mut buf));
        self.log(b", XPASS ");
        self.log(fmt_i64(self.xpassed.into(), &mut buf));
        self.log(b"\n");
    }
}

fn fmt_i64(n: i64, buf: &mut [u8; 24]) -> &[u8] {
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
