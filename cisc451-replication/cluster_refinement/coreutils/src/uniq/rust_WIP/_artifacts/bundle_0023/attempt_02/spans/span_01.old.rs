pub unsafe extern "C" fn mcel_isbasic(mut c: libc::c_char) -> bool {
    return (0 as libc::c_int <= c as libc::c_int
        && (c as libc::c_int) < MCEL_ERR_MIN as libc::c_int) as libc::c_int
        as libc::c_long != 0;
}