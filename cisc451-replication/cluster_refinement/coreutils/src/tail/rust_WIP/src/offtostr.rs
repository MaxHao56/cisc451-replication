use ::libc;
pub type __off_t = libc::c_long;
pub type off_t = __off_t;
#[no_mangle]
pub fn offtostr(mut i: off_t, mut buf: *mut libc::c_char) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = unsafe {
        buf.offset(
            (::core::mem::size_of::<off_t>() as u64)
                .wrapping_mul(8)
                .wrapping_sub(
                    (!(0 as off_t) < -(1 as i32) as off_t) as i32 as u64,
                )
                .wrapping_mul(146)
                .wrapping_add(484)
                .wrapping_div(485)
                .wrapping_add(
                    (!(0 as off_t) < -(1 as i32) as off_t) as i32 as u64,
                ) as isize,
        )
    };
    unsafe {
        *p = 0;
    }
    if i < 0 {
        loop {
            unsafe {
                p = p.offset(-1);
                *p = ('0' as i32 as i64 - i % 10) as libc::c_char;
                i /= 10;
                if !(i != 0) {
                    break;
                }
            }
        }
        unsafe {
            p = p.offset(-1);
            *p = '-' as i32 as libc::c_char;
        }
    } else {
        loop {
            unsafe {
                p = p.offset(-1);
                *p = ('0' as i32 as i64 + i % 10) as libc::c_char;
                i /= 10;
                if !(i != 0) {
                    break;
                }
            }
        }
    }
    return p;
}
