pub unsafe extern "C" fn xzalloc(mut s: size_t) -> *mut libc::c_void {
    return xcalloc(s, 1 as libc::c_int as size_t);
}