pub unsafe extern "C" fn c_isalpha(c: libc::c_int) -> bool {
    match c {
        97..=122 | 65..=90 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#