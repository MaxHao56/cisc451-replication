use ::libc;
pub type __uintmax_t = libc::c_ulong;
pub type uintmax_t = __uintmax_t;
#[no_mangle]
pub fn umaxtostr(i: u64, buf: &mut [libc::c_char]) -> *mut libc::c_char {
    let mut p = &mut buf[(::core::mem::size_of::<u64>() as u64)
        .wrapping_mul(8)
        .wrapping_sub((i64::MIN == 0) as u64)
        .wrapping_mul(146)
        .wrapping_add(484)
        .wrapping_div(485)
        .wrapping_add((i64::MIN == 0) as u64) as usize] as *mut libc::c_char;
    unsafe { *p = 0 };
    let mut i = i;
    if (i as i64) < 0 {
        loop {
            unsafe {
                p = p.offset(-1);
                *p = ('0' as i32 - (i % 10) as i32) as libc::c_char;
                i /= 10;
                if i == 0 {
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
                *p = ('0' as i32 + (i % 10) as i32) as libc::c_char;
                i /= 10;
                if i == 0 {
                    break;
                }
            }
        }
    }
    p
}
