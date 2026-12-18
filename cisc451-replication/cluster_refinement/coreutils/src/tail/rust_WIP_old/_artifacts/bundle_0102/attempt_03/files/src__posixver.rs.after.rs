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
pub unsafe extern "C" fn posix2_version() -> libc::c_int {
    let mut v: libc::c_long = 200809;
    let s = getenv(b"_POSIX2_VERSION\0" as *const u8 as *const libc::c_char);
    if !s.is_null() && *s != 0 {
        let mut endptr: *mut libc::c_char = std::ptr::null_mut();
        let val = strtol(s, &mut endptr, 10);
        if !endptr.is_null() && *endptr == 0 {
            v = val;
        }
    }
    v.clamp(libc::c_int::MIN as libc::c_long, libc::c_int::MAX as libc::c_long) as libc::c_int
}
