use ::libc;
extern "C" {
    fn setlocale(
        __category: libc::c_int,
        __locale: *const libc::c_char,
    ) -> *mut libc::c_char;
    fn memcpy(
        _: *mut libc::c_void,
        _: *const libc::c_void,
        _: libc::c_ulong,
    ) -> *mut libc::c_void;
    fn strlen(_: *const libc::c_char) -> libc::c_ulong;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn setlocale_null_unlocked(category: libc::c_int) -> Option<String> {
    let result = unsafe { setlocale(category, std::ptr::null()) };
    if result.is_null() {
        None
    } else {
        unsafe {
            let c_str = std::ffi::CStr::from_ptr(result);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
}
#[no_mangle]
pub fn setlocale_null_r_unlocked(
    category: libc::c_int,
    buf: &mut [libc::c_char],
) -> libc::c_int {
    let bufsize = buf.len();
    let result = setlocale_null_unlocked(category);
    match result {
        None => {
            if bufsize > 0 {
                buf[0] = 0;
            }
            22
        }
        Some(locale_str) => {
            let length = locale_str.len();
            if length < bufsize {
                buf[..length].copy_from_slice(locale_str.as_bytes().iter().map(|&b| b as libc::c_char).collect::<Vec<_>>().as_slice());
                if length < bufsize {
                    buf[length] = 0;
                }
                0
            } else {
                if bufsize > 0 {
                    buf[..bufsize - 1].copy_from_slice(locale_str.as_bytes().iter().take(bufsize - 1).map(|&b| b as libc::c_char).collect::<Vec<_>>().as_slice());
                    buf[bufsize - 1] = 0;
                }
                34
            }
        }
    }
}
