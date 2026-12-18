pub unsafe extern "C" fn c_islower(mut c: libc::c_int) -> bool {
    (97..=122).contains(&c)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn c_isprint(mut c: libc::c_int) -> bool {
    match c {
 