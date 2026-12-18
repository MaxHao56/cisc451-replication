pub unsafe extern "C" fn c_isupper(mut c: libc::c_int) -> bool {
    (65..=90).contains(&c)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p