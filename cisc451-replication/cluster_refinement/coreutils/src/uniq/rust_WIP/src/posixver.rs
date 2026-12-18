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
    let s: *const libc::c_char = unsafe {
        getenv(
            b"_POSIX2_VERSION\0" as *const u8 as *const libc::c_char,
        )
    };
    if !s.is_null() && unsafe { *s as libc::c_int != 0 } {
        let mut e: *mut libc::c_char = 0 as *mut libc::c_char;
        let mut i: libc::c_long = unsafe { strtol(s, &mut e, 10) };
        if unsafe { *e == 0 } {
            v = i;
        }
    }
    (if v < (libc::c_int::MIN as libc::c_long) {
        libc::c_int::MIN as libc::c_long
    } else if v < libc::c_int::MAX as libc::c_long {
        v
    } else {
        libc::c_int::MAX as libc::c_long
    }) as libc::c_int
}
