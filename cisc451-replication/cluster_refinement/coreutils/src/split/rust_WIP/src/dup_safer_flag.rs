use ::libc;
extern "C" {
    fn rpl_fcntl(fd: libc::c_int, action: libc::c_int, _: ...) -> libc::c_int;
}
#[no_mangle]
pub fn dup_safer_flag(fd: libc::c_int, flag: libc::c_int) -> libc::c_int {
    unsafe {
        rpl_fcntl(
            fd,
            if flag & 0o2000000 != 0 {
                1030
            } else {
                0
            },
            2 + 1,
        )
    }
}
