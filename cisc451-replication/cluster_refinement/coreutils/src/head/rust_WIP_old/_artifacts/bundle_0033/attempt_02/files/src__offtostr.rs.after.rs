use ::libc;
pub type __off_t = libc::c_long;
pub type off_t = __off_t;
#[no_mangle]
pub unsafe extern "C" fn offtostr(
    mut i: off_t,
    mut buf: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = buf.offset(
        (::core::mem::size_of::<off_t>() as libc::c_ulong)
            .wrapping_mul(8)
            .wrapping_sub(
                (!((0 as libc::c_int as off_t) < -(1 as libc::c_int) as off_t)) as libc::c_ulong,
            )
            .wrapping_mul(146)
            .wrapping_add(484)
            .wrapping_div(485)
            .wrapping_add(
                (!((0 as libc::c_int as off_t) < -(1 as libc::c_int) as off_t)) as libc::c_ulong,
            ) as isize,
    );
    *p = 0;
    if i < 0 {
        loop {
            p = p.offset(-1);
            *p = (b'0' as i8 - (i % 10) as i8) as libc::c_char;
            i /= 10;
            if !(i != 0) {
                break;
            }
        }
        p = p.offset(-1);
        *p = b'-' as libc::c_char;
    } else {
        loop {
            p = p.offset(-1);
            *p = (b'0' as i8 + (i % 10) as i8) as libc::c_char;
            i /= 10;
            if !(i != 0) {
                break;
            }
        }
    }
    p
}
