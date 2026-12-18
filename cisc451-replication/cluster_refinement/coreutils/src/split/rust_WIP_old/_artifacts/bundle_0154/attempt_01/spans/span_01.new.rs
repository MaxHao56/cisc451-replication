pub unsafe extern "C" fn xrealloc(
    p: *mut libc::c_void,
    s: size_t,
) -> *mut libc::c_void {
    let r = realloc(p, s);
    if r.is_null() && (p.is_null() || s != 0) {
        xalloc_die();
    }
    r
}