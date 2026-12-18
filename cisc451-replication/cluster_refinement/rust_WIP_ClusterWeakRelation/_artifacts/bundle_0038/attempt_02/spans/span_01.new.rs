#[linkage = "external"]
pub unsafe extern "C" fn c_iscntrl(c: libc::c_int) -> bool {
 