pub unsafe extern "C" fn mkostemp_safer(
    mut templ: *mut libc::c_char,
    mut flags: libc::c_int,
) -> libc::c_int {
    return fd_safer_flag(mkostemp(templ, flags), flags);
}