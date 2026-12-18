pub unsafe extern "C" fn c_isxdigit(c: libc::c_int) -> bool {
    matches!(c, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p