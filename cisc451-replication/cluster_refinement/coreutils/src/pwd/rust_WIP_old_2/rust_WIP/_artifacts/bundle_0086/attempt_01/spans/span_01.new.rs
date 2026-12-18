fn c_tolower(c: libc::c_int) -> libc::c_int {
    match c {
        65..=90 => c - 'A' as i32 + 'a' as i32,
        _ => c,
    }
}
#[no_mangle]
pub unsafe extern "C" fn c_strcasecmp(
 