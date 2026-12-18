pub fn c_strcasecmp(s1: *const libc::c_char, s2: *const libc::c_char) -> libc::c_int {
    if s1 == s2 {
        return 0;
    }

    let mut p1 = s1 as *const u8;
    let mut p2 = s2 as *const u8;

    unsafe {
        loop {
            let c1 = c_tolower(*p1 as i32) as u8;
            let c2 = c_tolower(*p2 as i32) as u8;

            if c1 == 0 {
                break;
            }

            p1 = p1.offset(1);
            p2 = p2.offset(1);

            if c1 != c2 {
                break;
            }
        }

        let c1 = c_tolower(*p1 as i32);
        let c2 = c_tolower(*p2 as i32);

        if 127 * 2 + 1 <= i32::MAX {
            c1 - c2
        } else {
            (c1 > c2) as i32 - (c1 < c2) as i32
        }
 