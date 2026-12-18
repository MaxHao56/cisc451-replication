pub unsafe extern "C" fn ximemdup0(
    p: *const libc::c_void,
    s: idx_t,
) -> *mut libc::c_char {
    let result: *mut libc::c_char = ximalloc((s + 1) as libc::c_long) as *mut libc::c_char;
    *result.offset(s as isize) = 0;
    memcpy(result as *mut libc::c_void, p, s as libc::c_ulong) as *mut libc::c_char
}
#[no_mangle]
p