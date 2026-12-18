pub unsafe extern "C" fn c_isgraph(c: libc::c_int) -> bool {
    match c {
        48..=57 | 97..=122 | 33..=47 | 58..=64 | 91..=96 | 123..=126 | 65..=90 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn c_islower(mut c: libc::c_int) -> bool {
    (97..=122).contains(&c)
}