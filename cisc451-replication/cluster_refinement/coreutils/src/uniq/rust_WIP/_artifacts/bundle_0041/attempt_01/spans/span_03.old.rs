pub unsafe extern "C" fn x2realloc(
    mut p: *mut libc::c_void,
    mut ps: *mut size_t,
) -> *mut libc::c_void {
    return x2nrealloc(p, ps, 1 as libc::c_int as size_t);
}