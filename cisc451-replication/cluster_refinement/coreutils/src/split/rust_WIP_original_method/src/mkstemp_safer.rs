use std::ffi::CString;
use std::io;
use std::os::unix::io::FromRawFd;
use std::fs::File;

use ::libc;
extern "C" {
    fn mkostemp(__template: *mut libc::c_char, __flags: libc::c_int) -> libc::c_int;
    fn mkstemp(__template: *mut libc::c_char) -> libc::c_int;
    fn fd_safer(_: libc::c_int) -> libc::c_int;
    fn fd_safer_flag(_: libc::c_int, _: libc::c_int) -> libc::c_int;
}
#[no_mangle]
pub fn mkstemp_safer(templ: &mut str) -> io::Result<i32> {
    let c_string = CString::new(templ.as_bytes()).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Template must not contain null bytes"))?;
    let mut c_string_mut = c_string.into_raw();

    let fd = unsafe { libc::mkstemp(c_string_mut) };

    unsafe {
        drop(CString::from_raw(c_string_mut)); // Reclaim ownership to prevent memory leak
    }

    if fd == -1 {
        return Err(io::Error::last_os_error());
    }

    unsafe { Ok(fd_safer(fd)) }
}

#[no_mangle]
pub unsafe extern "C" fn mkostemp_safer(
    mut templ: *mut libc::c_char,
    mut flags: libc::c_int,
) -> libc::c_int {
    return fd_safer_flag(mkostemp(templ, flags), flags);
}
