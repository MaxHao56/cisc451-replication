pub unsafe extern "C" fn imalloc(mut s: idx_t) -> *mut libc::c_void {
    return if s as libc::c_ulong <= 18446744073709551615 as libc::c_ulong {
        malloc(s as libc::c_ulong)
    } else {
        _gl_alloc_nomem()
    };
}