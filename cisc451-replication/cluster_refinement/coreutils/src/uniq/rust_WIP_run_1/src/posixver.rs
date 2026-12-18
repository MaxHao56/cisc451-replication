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
    let s = unsafe {
        let s = getenv(b"_POSIX2_VERSION\0".as_ptr() as *const i8);
        if !s.is_null() && *s != 0 {
            let mut e: *mut i8 = std::ptr::null_mut();
            let i = strtol(s, &mut e, 10);
            if *e == 0 {
                v = i;
            }
        }
        v
    };

    if s < i32::MIN as i64 {
        i32::MIN
    } else if s < i32::MAX as i64 {
        s as i32
    } else {
        i32::MAX
    }
}
