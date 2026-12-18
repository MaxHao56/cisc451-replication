pub unsafe extern "C" fn ximemdup0(
    p: *const libc::c_void,
    s: idx_t,
) -> *mut libc::c_char {
    let mut result: *mut libc::c_char = ximalloc((s as usize + 1) as idx_t) as *mut libc::c_char;
    *result.offset(s as isize) = 0;
    memcpy(result as *mut libc::c_void, p, s as libc::c_ulong) as *mut libc::c_char
}
#[no_mangle]
p