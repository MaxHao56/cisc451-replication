pub fn c_isalnum(c: libc::c_int) -> bool {
    c.is_ascii_alphanumeric()
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn c_isalpha(c: libc::c_int) -> bool {
    match c {
        97..=122 | 65..=90 => true,
 