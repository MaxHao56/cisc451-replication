pub fn c_isalnum(c: libc::c_int) -> bool {
    (c >= '0' as i32 && c <= '9' as i32) ||
    (c >= 'a' as i32 && c <= 'z' as i32) ||
    (c >= 'A' as i32 && c <= 'Z' as i32)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn c_isalpha(c: libc::c_int) -> bool {
 