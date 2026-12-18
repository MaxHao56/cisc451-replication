pub fn c_isxdigit(c: libc::c_int) -> bool {
    match c {
        48..=57 | 97..=102 | 65..=70 => true,
        _ => false,
    }
}
#