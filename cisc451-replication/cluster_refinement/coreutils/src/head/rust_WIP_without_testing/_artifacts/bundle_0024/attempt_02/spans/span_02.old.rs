unsafe extern "C" fn bkm_scale_by_power(
    mut x: *mut uintmax_t,
    mut base: libc::c_int,
    mut power: libc::c_int,
) -> strtol_error {
    let mut err: strtol_error = LONGINT_OK;
    loop {
        let fresh8 = power;
        power = power - 1;
        if !(fresh8 != 0) {
            break;
        }
        err = ::core::mem::transmute::<
            libc::c_uint,
            strtol_error,
        >(err as libc::c_uint | bkm_scale(x, base) as libc::c_uint);
    }
    return err;
}