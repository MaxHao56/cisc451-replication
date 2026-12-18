use ::libc;
extern "C" {
    fn setlocale_null_r(
        category: libc::c_int,
        buf: *mut libc::c_char,
        bufsize: size_t,
    ) -> libc::c_int;
    fn strcmp(_: *const libc::c_char, _: *const libc::c_char) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn hard_locale(category: libc::c_int) -> bool {
    let mut locale = [0i8; 257];
    unsafe {
        if setlocale_null_r(
            category,
            locale.as_mut_ptr(),
            core::mem::size_of::<[libc::c_char; 257]>() as libc::c_ulong,
        ) != 0
        {
            return false;
        }
        let locale_ptr = locale.as_ptr() as *const libc::c_char;
        let c_str = b"C\0".as_ptr() as *const libc::c_char;
        let posix_str = b"POSIX\0".as_ptr() as *const libc::c_char;

        if strcmp(locale_ptr, c_str) == 0 || strcmp(locale_ptr, posix_str) == 0 {
            return false;
        }
        return true;
    }
}
