pub fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = if s == 0 { 1 } else { s as libc::size_t };
        let p = unsafe { realloc(p, size.try_into().unwrap()) };
        p
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[no_mangle]
#