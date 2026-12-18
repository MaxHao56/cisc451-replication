pub fn c_isalpha(c: libc::c_int) -> bool {
    matches!(c, 97..=122 | 65..=90)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn c_isascii(c: libc::c_int) -> bool {
    match c {
 