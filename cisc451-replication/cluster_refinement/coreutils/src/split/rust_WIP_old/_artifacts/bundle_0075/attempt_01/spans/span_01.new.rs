pub unsafe extern "C" fn xzalloc(s: size_t) -> *mut libc::c_void {
    xcalloc(s, 1 as libc::c_int as size_t)
}