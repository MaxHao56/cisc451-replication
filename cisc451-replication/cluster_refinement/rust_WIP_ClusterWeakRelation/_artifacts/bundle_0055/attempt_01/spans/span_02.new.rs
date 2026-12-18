pub unsafe extern "C" fn mkstemp_safer(templ: *mut libc::c_char) -> libc::c_int {
    fd_safer(mkstemp(templ))
}