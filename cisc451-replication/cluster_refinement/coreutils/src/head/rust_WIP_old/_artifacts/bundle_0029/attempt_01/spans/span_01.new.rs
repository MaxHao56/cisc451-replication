pub fn c_isblank(c: libc::c_int) -> bool {
    c == ' ' as i32 || c == '\t' as i32
}