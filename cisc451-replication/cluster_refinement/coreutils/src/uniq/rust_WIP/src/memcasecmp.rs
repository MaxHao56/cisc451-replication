use ::libc;
extern "C" {
    fn toupper(_: libc::c_int) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn memcasecmp(
    vs1: *const libc::c_void,
    vs2: *const libc::c_void,
    n: size_t,
) -> libc::c_int {
    let mut i: size_t = 0;
    let s1: *const libc::c_char = vs1 as *const libc::c_char;
    let s2: *const libc::c_char = vs2 as *const libc::c_char;
    i = 0;
    while i < n {
        let u1: libc::c_uchar = unsafe { *s1.offset(i as isize) } as libc::c_uchar;
        let u2: libc::c_uchar = unsafe { *s2.offset(i as isize) } as libc::c_uchar;
        let u1_int: libc::c_int = u1 as libc::c_int;
        let u2_int: libc::c_int = u2 as libc::c_int;
        let u1_upper: libc::c_int = unsafe { toupper(u1_int) };
        let u2_upper: libc::c_int = unsafe { toupper(u2_int) };

        let diff: libc::c_int = if 127 * 2 + 1 <= i32::MAX {
            u1_upper - u2_upper
        } else {
            (u1_upper > u2_upper) as libc::c_int - (u1_upper < u2_upper) as libc::c_int
        };

        if diff != 0 {
            return diff;
        }
        i = i.wrapping_add(1);
    }
    0
}
