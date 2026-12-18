pub unsafe extern "C" fn xzalloc(s: size_t) -> *mut libc::c_void {
    return xcalloc(s, 1 as size_t);
}