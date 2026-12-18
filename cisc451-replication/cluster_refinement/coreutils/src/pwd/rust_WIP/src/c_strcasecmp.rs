use ::libc;
#[inline]
fn c_tolower(c: i32) -> i32 {
    match c {
        65..=90 => c - 'A' as i32 + 'a' as i32,
        _ => c,
    }
}
#[no_mangle]
pub fn c_strcasecmp(s1: *const libc::c_char, s2: *const libc::c_char) -> libc::c_int {
    let mut p1 = s1 as *const libc::c_uchar;
    let mut p2 = s2 as *const libc::c_uchar;
    let mut c1: libc::c_uchar = 0;
    let mut c2: libc::c_uchar = 0;

    if p1 == p2 {
        return 0;
    }

    loop {
        c1 = c_tolower(unsafe { *p1 } as i32) as libc::c_uchar;
        c2 = c_tolower(unsafe { *p2 } as i32) as libc::c_uchar;

        if c1 as libc::c_int == '\0' as i32 {
            break;
        }

        p1 = unsafe { p1.offset(1) };
        p2 = unsafe { p2.offset(1) };

        if c1 as libc::c_int != c2 as libc::c_int {
            break;
        }
    }

    if 127 * 2 + 1 <= i32::MAX {
        c1 as libc::c_int - c2 as libc::c_int
    } else {
        (c1 as libc::c_int > c2 as libc::c_int) as libc::c_int
            - ((c1 as libc::c_int) < c2 as libc::c_int) as libc::c_int
    }
}
