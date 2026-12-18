pub unsafe extern "C" fn c_isprint(c: libc::c_int) -> bool {
    match c {
        32 | 48..=57 | 97..=122 | 33..=47 | 58..=64 | 91..=96 | 123..=126 | 65..=90 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn c_ispunct(mut c: libc::c_int) -> bool {
    match c {
 