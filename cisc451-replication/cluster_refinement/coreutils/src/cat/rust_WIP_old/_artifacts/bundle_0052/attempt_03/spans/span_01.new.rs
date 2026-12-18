pub fn ximemdup0(p: *const libc::c_void, s: idx_t) -> *mut libc::c_char {
    unsafe {
        let mut result = ximalloc(s + 1) as *mut libc::c_char;
        *result.offset(s as isize) = 0;
        memcpy(result as *mut libc::c_void, p, s as u64);
        result
    }
}
#[no_mangle]
p