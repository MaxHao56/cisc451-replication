pub fn c_islower(c: libc::c_int) -> bool {
    match c {
        97..=122 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#