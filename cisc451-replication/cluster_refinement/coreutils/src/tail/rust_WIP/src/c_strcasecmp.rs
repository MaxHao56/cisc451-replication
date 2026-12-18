use ::libc;
#[inline]
fn c_tolower(c: i32) -> i32 {
    match c {
        65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80
        | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 => {
            c - 'A' as i32 + 'a' as i32
        }
        _ => c,
    }
}
#[no_mangle]
pub fn c_strcasecmp(
    s1: *const libc::c_char,
    s2: *const libc::c_char,
) -> libc::c_int {
    let p1 = s1 as *const u8;
    let p2 = s2 as *const u8;
    if p1 == p2 {
        return 0;
    }

    unsafe {
        let mut c1: u8;
        let mut c2: u8;
        let mut ptr1 = p1;
        let mut ptr2 = p2;

        loop {
            c1 = c_tolower(*ptr1 as i32) as u8;
            c2 = c_tolower(*ptr2 as i32) as u8;

            if c1 as i32 == '\0' as i32 {
                break;
            }

            ptr1 = ptr1.offset(1);
            ptr2 = ptr2.offset(1);

            if c1 as i32 != c2 as i32 {
                break;
            }
        }

        if 127 * 2 + 1 <= i32::MAX {
            c1 as i32 - c2 as i32
        } else {
            (c1 > c2) as i32 - (c1 < c2) as i32
        }
    }
}
