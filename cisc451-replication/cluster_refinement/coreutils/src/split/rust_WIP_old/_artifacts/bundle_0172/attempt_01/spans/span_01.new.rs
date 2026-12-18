pub unsafe extern "C" fn xreallocarray(
    p: *mut libc::c_void,
    n: size_t,
    s: size_t,
) -> *mut libc::c_void {
    let r = reallocarray(p, n, s);
    if r.is_null() && (p.is_null() || n != 0 && s != 0) {
        xalloc_die();
    }
    r
}