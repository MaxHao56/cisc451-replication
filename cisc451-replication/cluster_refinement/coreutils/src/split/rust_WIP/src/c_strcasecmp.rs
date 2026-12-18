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
    let p1 = s1 as *const u8;
    let p2 = s2 as *const u8;
    if p1 == p2 {
        return 0;
    }

    let mut p1_offset = p1;
    let mut p2_offset = p2;

    loop {
        let c1 = c_tolower(unsafe { *p1_offset } as i32) as u8;
        let c2 = c_tolower(unsafe { *p2_offset } as i32) as u8;

        if c1 as i32 == '\0' as i32 {
            break;
        }

        p1_offset = unsafe { p1_offset.offset(1) };
        p2_offset = unsafe { p2_offset.offset(1) };

        if c1 as i32 != c2 as i32 {
            break;
        }
    }

    let c1 = c_tolower(unsafe { *p1_offset } as i32) as u8;
    let c2 = c_tolower(unsafe { *p2_offset } as i32) as u8;

    if 127 * 2 + 1 <= i32::MAX {
        c1 as i32 - c2 as i32
    } else {
        (c1 > c2) as i32 - (c1 < c2) as i32
    }
}
