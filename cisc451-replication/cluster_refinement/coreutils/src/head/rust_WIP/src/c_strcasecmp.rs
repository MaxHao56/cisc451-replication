use ::libc;
#[inline]
fn c_tolower(c: i32) -> i32 {
    match c {
        65..=90 => c - 'A' as i32 + 'a' as i32,
        _ => c,
    }
}
#[no_mangle]
pub fn c_strcasecmp(s1: *const i8, s2: *const i8) -> i32 {
    unsafe {
        let mut p1 = s1 as *const u8;
        let mut p2 = s2 as *const u8;
        let mut c1: u8;
        let mut c2: u8;

        if p1 == p2 {
            return 0;
        }

        loop {
            c1 = c_tolower(*p1 as i32) as u8;
            c2 = c_tolower(*p2 as i32) as u8;

            if c1 == 0 {
                break;
            }

            p1 = p1.offset(1);
            p2 = p2.offset(1);

            if c1 != c2 {
                break;
            }
        }

        c1 as i32 - c2 as i32
    }
}
