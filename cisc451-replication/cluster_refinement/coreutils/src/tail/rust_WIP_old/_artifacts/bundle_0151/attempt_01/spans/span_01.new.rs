unsafe extern "C" fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
    __gl_setmode(fd, mode)
}
#[inline]
unsafe extern "C" fn is_local_fs_type(mut magic: libc::c_ulong) -> libc::c_int {
 