pub unsafe extern "C" fn mcel_tocmp(
    mut to: Option::<unsafe extern "C" fn(wint_t) -> wint_t>,
    mut c1: mcel_t,
    mut c2: mcel_t,
) -> libc::c_int {
    let mut cmp: libc::c_int = mcel_cmp(c1, c2);
    if (c1.err as libc::c_int - c2.err as libc::c_int | (cmp == 0) as libc::c_int)
        as libc::c_long != 0
    {
        return cmp;
    }
    let mut ch1: libc::c_int = to.expect("non-null function pointer")(c1.ch)
        as libc::c_int;
    let mut ch2: libc::c_int = to.expect("non-null function pointer")(c2.ch)
        as libc::c_int;
    return ch1 - ch2;
}