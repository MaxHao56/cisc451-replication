use ::libc;
#[inline]
unsafe extern "C" fn c_tolower(mut c: libc::c_int) -> libc::c_int {
    match c {
        65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80
        | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 => {
            return c - 'A' as i32 + 'a' as i32;
        }
        _ => return c,
    };
}
#[no_mangle]
pub unsafe extern "C" fn c_strcasecmp(
    s1: *const libc::c_char,
    s2: *const libc::c_char,
) -> libc::c_int {
    let mut p1 = s1 as *const libc::c_uchar;
    let mut p2 = s2 as *const libc::c_uchar;

    if p1 == p2 {
        return 0;
    }

    loop {
        let c1 = c_tolower(*p1 as libc::c_int) as libc::c_uchar;
        let c2 = c_tolower(*p2 as libc::c_int) as libc::c_uchar;

        if c1 as libc::c_int == '\0' as i32 {
            break;
        }

        p1 = p1.offset(1);
        p2 = p2.offset(1);

        if c1 != c2 {
            break;
        }
    }

    if 127 * 2 + 1 <= i32::MAX {
        c1 as libc::c_int - c2 as libc::c_int
    } else {
        (c1 > c2) as libc::c_int - (c1 < c2) as libc::c_int
    }
}
