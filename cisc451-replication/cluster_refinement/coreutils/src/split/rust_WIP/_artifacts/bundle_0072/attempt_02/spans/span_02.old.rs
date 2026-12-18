pub unsafe extern "C" fn mkstemp_safer(mut templ: *mut libc::c_char) -> libc::c_int {
    return fd_safer(mkstemp(templ));
}