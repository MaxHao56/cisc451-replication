pub unsafe extern "C" fn mcel_cmp(mut c1: mcel_t, mut c2: mcel_t) -> libc::c_int {
    let mut ch1: libc::c_int = c1.ch as libc::c_int;
    let mut ch2: libc::c_int = c2.ch as libc::c_int;
    return (c1.err as libc::c_int - c2.err as libc::c_int)
        * ((1 as libc::c_int) << MCEL_ERR_SHIFT as libc::c_int) + (ch1 - ch2);
}