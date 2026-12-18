pub fn c_isalpha(c: i32) -> bool {
    match c {
        97..=122 | 65..=90 => true,
        _ => false,
    }
}
#[no_mangle]
#[inline]
#