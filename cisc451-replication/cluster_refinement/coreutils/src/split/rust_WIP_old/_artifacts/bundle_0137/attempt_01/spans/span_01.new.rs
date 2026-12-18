unsafe extern "C" fn bkm_scale_by_power(
    mut x: *mut uintmax_t,
    mut base: libc::c_int,
    mut power: libc::c_int,
) -> strtol_error {
    let mut err: strtol_error = LONGINT_OK;
    while power != 0 {
        err = core::mem::transmute::<libc::c_uint, strtol_error>(
            err as libc::c_uint | bkm_scale(x, base) as libc::c_uint,
        );
        power -= 1;
    }
    err
}
#[no_mangle]
pub unsafe extern "C" fn xstrtoumax(
    mut s: *const libc::c_char,
    mut ptr: *mut *mut libc::c_char,
 