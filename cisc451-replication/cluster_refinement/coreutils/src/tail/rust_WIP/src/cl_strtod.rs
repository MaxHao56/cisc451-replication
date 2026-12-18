use ::libc;
extern "C" {
    fn c_strtod(
        nptr: *const libc::c_char,
        endptr: *mut *mut libc::c_char,
    ) -> libc::c_double;
    fn __errno_location() -> *mut libc::c_int;
    fn strtod(_: *const libc::c_char, _: *mut *mut libc::c_char) -> libc::c_double;
}
#[no_mangle]
pub fn cl_strtod(nptr: *const i8, endptr: *mut *mut i8) -> f64 {
    let mut end: *mut i8 = std::ptr::null_mut();
    let mut d: f64 = unsafe { strtod(nptr, &mut end) };
    if !end.is_null() {
        let strtod_errno: i32 = unsafe { *__errno_location() };
        let mut c_end: *mut i8 = std::ptr::null_mut();
        let mut c: f64 = unsafe { c_strtod(nptr, &mut c_end) };
        if end < c_end {
            d = c;
            end = c_end;
        } else {
            unsafe { *__errno_location() = strtod_errno };
        }
    }
    if !endptr.is_null() {
        unsafe { *endptr = end };
    }
    return d;
}
