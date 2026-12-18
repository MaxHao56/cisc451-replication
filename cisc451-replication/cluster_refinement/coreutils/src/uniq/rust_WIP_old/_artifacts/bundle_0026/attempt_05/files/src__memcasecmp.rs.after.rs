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
    let s1 = vs1 as *const libc::c_char;
    let s2 = vs2 as *const libc::c_char;

    for i in 0..n {
        let u1 = *s1.offset(i as isize) as libc::c_uchar;
        let u2 = *s2.offset(i as isize) as libc::c_uchar;

        let u1_upper = toupper(u1 as libc::c_int);
        let u2_upper = toupper(u2 as libc::c_int);

        let diff = if i32::MAX >= 255 {
            u1_upper - u2_upper
        } else {
            (u1_upper > u2_upper) as libc::c_int - (u1_upper < u2_upper) as libc::c_int
        };

        if diff != 0 {
            return diff;
        }
    }

    0
}
