pub unsafe extern "C" fn mkostemp_safer(
    templ: *mut libc::c_char,
    flags: libc::c_int,
) -> libc::c_int {
    fd_safer_flag(mkostemp(templ, flags), flags)
}