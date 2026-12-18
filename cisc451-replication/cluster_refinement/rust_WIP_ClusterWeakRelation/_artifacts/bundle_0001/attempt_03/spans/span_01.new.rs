pub unsafe extern "C" fn c_isdigit(c: libc::c_int) -> bool {
    (48..=57).contains(&c)
}
#[no_mangle]
#[inline]
#