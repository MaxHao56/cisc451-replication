pub unsafe extern "C" fn c_isdigit(c: libc::c_int) -> bool {
    match c {
        48..=57 => true,
        _ => false,
    }
}