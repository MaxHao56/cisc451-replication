use ::libc;
#[inline]
fn c_tolower(c: i32) -> i32 {
    match c {
        65..=90 => c - 'A' as i32 + 'a' as i32,
        _ => c,
    }
}
#[no_mangle]
pub fn c_strcasecmp(s1: *const libc::c_char, s2: *const libc::c_char) -> i32 {
    let mut p1 = s1 as *const u8;
    let mut p2 = s2 as *const u8;
    if p1 == p2 {
        return 0;
    }

    loop {
        let c1 = c_tolower(unsafe { *p1 } as i32) as u8;
        let c2 = c_tolower(unsafe { *p2 } as i32) as u8;

        if c1 == 0 {
            break;
        }

        unsafe {
            p1 = p1.offset(1);
            p2 = p2.offset(1);
        }

        if c1 != c2 {
            break;
        }
    }

    let c1 = c_tolower(unsafe { *p1 } as i32) as u8;
    let c2 = c_tolower(unsafe { *p2 } as i32) as u8;

    if i32::MAX / 2 + 1 <= i32::MAX {
        c1 as i32 - c2 as i32
    } else {
        (c1 > c2) as i32 - (c1 < c2) as i32
    }
}
