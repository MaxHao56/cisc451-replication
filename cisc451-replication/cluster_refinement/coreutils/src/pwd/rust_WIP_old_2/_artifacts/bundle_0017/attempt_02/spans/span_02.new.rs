pub unsafe extern "C" fn c_isxdigit(c: libc::c_int) -> bool {
    matches!(c, 48..=57 | 97..=102 | 65..=70)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p