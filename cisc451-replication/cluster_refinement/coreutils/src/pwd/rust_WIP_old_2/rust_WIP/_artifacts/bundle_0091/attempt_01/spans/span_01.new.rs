pub unsafe extern "C" fn xireallocarray(
    p: *mut libc::c_void,
    n: idx_t,
    s: idx_t,
) -> *mut libc::c_void {
    check_nonnull(ireallocarray(p, n, s))
}