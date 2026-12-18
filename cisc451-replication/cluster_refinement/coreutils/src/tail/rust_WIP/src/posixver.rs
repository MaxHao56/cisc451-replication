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
pub fn posix2_version() -> i32 {
    let mut v: i64 = 200809;
    let s = unsafe { getenv(b"_POSIX2_VERSION\0".as_ptr() as *const libc::c_char) };
    if !s.is_null() && unsafe { *s as i32 != 0 } {
        let mut e: *mut libc::c_char = std::ptr::null_mut();
        let i = unsafe { strtol(s, &mut e, 10) };
        if unsafe { *e == 0 } {
            v = i;
        }
    }
    if v < i32::MIN as i64 {
        i32::MIN
    } else if v < i32::MAX as i64 {
        v as i32
    } else {
        i32::MAX
    }
}
