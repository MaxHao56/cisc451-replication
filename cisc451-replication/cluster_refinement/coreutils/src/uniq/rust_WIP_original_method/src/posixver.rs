use std;

use ::libc;
extern "C" {
    fn strtol(
        _: *const libc::c_char,
        _: *mut *mut libc::c_char,
        _: libc::c_int,
    ) -> libc::c_long;
    fn getenv(__name: *const libc::c_char) -> *mut libc::c_char;
}
#[no_mangle]
pub fn posix2_version() -> libc::c_int {
    let mut v: libc::c_long = 200809;

    if let Ok(s) = std::env::var("_POSIX2_VERSION") {
        if !s.is_empty() {
            if let Ok(i) = s.parse::<libc::c_long>() {
                v = i;
            }
        }
    }

    v.clamp(libc::c_int::MIN as libc::c_long, libc::c_int::MAX as libc::c_long) as libc::c_int
}

