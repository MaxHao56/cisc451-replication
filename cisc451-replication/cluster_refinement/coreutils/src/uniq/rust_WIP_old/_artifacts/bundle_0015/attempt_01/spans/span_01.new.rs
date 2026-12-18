pub unsafe extern "C" fn ximemdup(
    p: *const libc::c_void,
    s: idx_t,
) -> *mut libc::c_void {
    memcpy(ximalloc(s), p, s as libc::c_ulong)
}