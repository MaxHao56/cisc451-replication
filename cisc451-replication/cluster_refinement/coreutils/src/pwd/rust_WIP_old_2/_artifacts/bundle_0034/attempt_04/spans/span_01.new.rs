pub unsafe extern "C" fn c_isspace(c: libc::c_int) -> bool {
    [32, 9, 10, 11, 12, 13].contains(&c)
}
#[no_mangle]
#[inline]
#