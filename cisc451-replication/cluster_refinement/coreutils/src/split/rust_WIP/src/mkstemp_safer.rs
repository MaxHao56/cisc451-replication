use ::libc;
extern "C" {
    fn mkostemp(__template: *mut libc::c_char, __flags: libc::c_int) -> libc::c_int;
    fn mkstemp(__template: *mut libc::c_char) -> libc::c_int;
    fn fd_safer(_: libc::c_int) -> libc::c_int;
    fn fd_safer_flag(_: libc::c_int, _: libc::c_int) -> libc::c_int;
}
#[no_mangle]
pub fn mkstemp_safer(templ: *mut libc::c_char) -> libc::c_int {
    let fd = unsafe { mkstemp(templ) };
    unsafe { fd_safer(fd) }
}
#[no_mangle]
pub fn mkostemp_safer(templ: *mut libc::c_char, flags: libc::c_int) -> libc::c_int {
    let fd = unsafe { mkostemp(templ, flags) };
    unsafe { fd_safer_flag(fd, flags) }
}
