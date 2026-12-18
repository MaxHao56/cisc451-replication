use ::libc;
extern "C" {
    fn toupper(_: libc::c_int) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub unsafe extern "C" fn memcasecmp(
    vs1: *const libc::c_void,
    vs2: *const libc::c_void,
    n: size_t,
) -> libc::c_int {
    let mut i: size_t = 0;
    let s1: *const libc::c_char = vs1 as *const libc::c_char;
    let s2: *const libc::c_char = vs2 as *const libc::c_char;
    i = 0;
    while i < n {
        let u1: libc::c_uchar = *s1.offset(i as isize) as libc::c_uchar;
        let u2: libc::c_uchar = *s2.offset(i as isize) as libc::c_uchar;
        let U1: libc::c_int = toupper(u1 as libc::c_int);
        let U2: libc::c_int = toupper(u2 as libc::c_int);
        let diff: libc::c_int = if 127 * 2 + 1 <= i32::MAX {
            U1 - U2
        } else {
            (U1 > U2) as libc::c_int - (U1 < U2) as libc::c_int
        };
        if diff != 0 {
            return diff;
        }
        i = i.wrapping_add(1);
    }
    0
}
