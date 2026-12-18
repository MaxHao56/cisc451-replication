pub unsafe extern "C" fn c_isalnum(c: libc::c_int) -> bool {
    match c {
        48..=57 | 65..=90 | 97..=122 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p