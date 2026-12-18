pub fn c_isdigit(c: i32) -> bool {
    match c {
        48..=57 => true,
        _ => false,
    }
}