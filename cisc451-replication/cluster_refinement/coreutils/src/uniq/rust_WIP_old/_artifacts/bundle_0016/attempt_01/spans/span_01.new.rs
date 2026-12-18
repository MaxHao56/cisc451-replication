pub unsafe extern "C" fn mcel_tocmp(
    to: Option<unsafe extern "C" fn(wint_t) -> wint_t>,
    c1: mcel_t,
    c2: mcel_t,
) -> libc::c_int {
    let cmp: libc::c_int = mcel_cmp(c1, c2);
    if (c1.err as libc::c_int - c2.err as libc::c_int != 0) || cmp == 0 {
        return cmp;
    }
    let ch1: libc::c_int = to.expect("non-null function pointer")(c1.ch) as libc::c_int;
    let ch2: libc::c_int = to.expect("non-null function pointer")(c2.ch) as libc::c_int;
    ch1 - ch2
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p