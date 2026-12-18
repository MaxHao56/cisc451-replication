pub unsafe extern "C" fn mcel_cmp(c1: mcel_t, c2: mcel_t) -> libc::c_int {
    let ch1 = c1.ch as libc::c_int;
    let ch2 = c2.ch as libc::c_int;
    (c1.err as libc::c_int - c2.err as libc::c_int) * ((1 as libc::c_int) << MCEL_ERR_SHIFT as libc::c_int) + (ch1 - ch2)
}
#