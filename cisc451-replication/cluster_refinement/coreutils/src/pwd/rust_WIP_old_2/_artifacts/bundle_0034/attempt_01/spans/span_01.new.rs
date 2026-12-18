pub unsafe extern "C" fn c_isspace(c: libc::c_int) -> bool {
    match c {
        32 | 9 | 10 | 11 | 12 | 13 => true,
        _ => false,
    }
}