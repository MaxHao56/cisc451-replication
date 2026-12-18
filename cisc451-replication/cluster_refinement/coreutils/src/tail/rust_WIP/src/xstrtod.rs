use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
}
#[no_mangle]
pub fn xstrtod(
    str: *const libc::c_char,
    ptr: *mut *const libc::c_char,
    result: *mut libc::c_double,
    convert: Option<unsafe extern "C" fn(*const libc::c_char, *mut *mut libc::c_char) -> libc::c_double>,
) -> bool {
    let mut val: libc::c_double = 0.0;
    let mut terminator: *mut libc::c_char = std::ptr::null_mut();
    let mut ok: bool = true;
    unsafe {
        *__errno_location() = 0;
        val = convert.expect("non-null function pointer")(str, &mut terminator);
        if terminator == str as *mut libc::c_char
            || ptr.is_null() && terminator.is_null()
        {
            ok = false;
        } else if val != 0.0 && *__errno_location() == 34
        {
            ok = false;
        }
        if !ptr.is_null() {
            *ptr = terminator;
        }
        *result = val;
    }
    return ok;
}
