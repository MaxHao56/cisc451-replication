pub fn quote(arg: *const libc::c_char) -> *const libc::c_char {
    unsafe { quote_n(0, arg) }
}