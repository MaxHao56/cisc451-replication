
use ::libc;
extern "C" {
    fn rpl_fcntl(fd: libc::c_int, action: libc::c_int, _: ...) -> libc::c_int;
}
#[no_mangle]
pub fn dup_safer(fd: libc::c_int) -> libc::c_int {
    unsafe { rpl_fcntl(fd, 0, libc::F_DUPFD) }
}

