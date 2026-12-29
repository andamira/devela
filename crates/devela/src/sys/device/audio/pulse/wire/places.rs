//
//! Where the server and the cookie are, like the library of PulseAudio finds them.
//

use super::codec::COOKIE;
use crate::{CStr, Linux, is};

/// The longest path that's considered.
const PATH: usize = 256;

/// Returns the path of the first Unix socket in a value of `PULSE_SERVER`.
///
/// It's a list of addresses, where each can start with the identifier of a machine
/// between braces.
pub(super) fn unix_server(list: &[u8]) -> Option<&[u8]> {
    list.split(u8::is_ascii_whitespace).find_map(|mut address| {
        if address.first() == Some(&b'{') {
            address = &address[address.iter().position(|&b| b == b'}')? + 1..];
        }
        let path = address.strip_prefix(b"unix:").unwrap_or(address);
        is! { path.first() == Some(&b'/'), Some(path), None }
    })
}

/// Joins the value of an environment variable and a suffix, into a path.
fn path_from<'a>(variable: &[u8], suffix: &[u8], out: &'a mut [u8; PATH]) -> Option<&'a CStr> {
    let mut value = [0; PATH];
    let value = Linux::initial_env(variable, &mut value).ok()??;
    is! { value.is_empty(), return None }
    join(value, suffix, out)
}
fn join<'a>(start: &[u8], end: &[u8], out: &'a mut [u8; PATH]) -> Option<&'a CStr> {
    let len = start.len() + end.len();
    is! { len >= PATH, return None }
    out[..start.len()].copy_from_slice(start);
    out[start.len()..len].copy_from_slice(end);
    out[len] = 0;
    CStr::from_bytes_with_nul(&out[..=len]).ok()
}

/// Calls `connect` with the path of each place where the server can be,
/// until one returns something.
pub(super) fn find_server<T>(mut connect: impl FnMut(&CStr) -> Option<T>) -> Option<T> {
    let mut out = [0; PATH];
    let mut list = [0; PATH];
    // Only the given server is tried, like the library does.
    match Linux::initial_env(b"PULSE_SERVER", &mut list) {
        Ok(Some(list)) if !list.is_empty() => {
            return connect(join(unix_server(list)?, b"", &mut out)?);
        }
        Ok(_) => {}
        Err(_) => return None,
    }
    if let Some(path) = path_from(b"PULSE_RUNTIME_PATH", b"/native", &mut out)
        && let Some(found) = connect(path)
    {
        return Some(found);
    }
    connect(path_from(b"XDG_RUNTIME_DIR", b"/pulse/native", &mut out)?)
}

/// Returns the cookie of the user, or zeros if there's none.
///
/// Some servers don't check it.
pub(super) fn cookie() -> [u8; COOKIE] {
    let places: [(&[u8], &[u8]); 4] = [
        (b"PULSE_COOKIE", b""),
        (b"XDG_CONFIG_HOME", b"/pulse/cookie"),
        (b"HOME", b"/.config/pulse/cookie"),
        (b"HOME", b"/.pulse-cookie"),
    ];
    for (variable, suffix) in places {
        let (mut out, mut cookie) = ([0; PATH], [0; COOKIE]);
        if let Some(path) = path_from(variable, suffix, &mut out)
            && Linux::read_file_exact(path, &mut cookie).is_ok()
        {
            return cookie;
        }
    }
    [0; COOKIE]
}
