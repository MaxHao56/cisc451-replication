pub unsafe extern "C" fn mcel_err(mut err: libc::c_uchar) -> mcel_t {
    if MCEL_ERR_MIN as libc::c_int <= err as libc::c_int {} else {
        unreachable!();
    };
    return {
        let mut init = mcel_t {
            ch: 0,
            err: err,
            len: 1 as libc::c_int as libc::c_uchar,
        };
        init
    };
}