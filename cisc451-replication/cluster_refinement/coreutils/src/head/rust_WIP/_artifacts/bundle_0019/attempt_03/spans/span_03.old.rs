pub unsafe extern "C" fn ximemdup(
    mut p: *const libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    return memcpy(ximalloc(s), p, s as libc::c_ulong);
}