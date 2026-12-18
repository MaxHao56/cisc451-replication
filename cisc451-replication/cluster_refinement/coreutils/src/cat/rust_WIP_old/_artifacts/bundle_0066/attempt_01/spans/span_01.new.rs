pub fn c_isblank(c: i32) -> bool {
    c == ' ' as i32 || c == '\t' as i32
}