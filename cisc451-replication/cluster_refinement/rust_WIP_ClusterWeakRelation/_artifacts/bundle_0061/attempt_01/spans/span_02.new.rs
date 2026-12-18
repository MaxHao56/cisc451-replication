unsafe fn bkm_scale_by_power(
    x: *mut uintmax_t,
    base: libc::c_int,
    power: libc::c_int,
) -> strtol_error {
    let mut err: strtol_error = LONGINT_OK;
    let mut power = power;
    for _ in 0..power {
        err = core::mem::transmute::<libc::c_uint, strtol_error>(
            err as libc::c_uint | bkm_scale(x, base) as libc::c_uint,
        );
    }
    err
}
#[no_mangle]
pub unsafe extern "C" fn xstrtoumax(
    mut s: *const libc::c_char,
    mut ptr: *mut *mut libc::c_char,
 