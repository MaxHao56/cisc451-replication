pub unsafe extern "C" fn quote(arg: *const libc::c_char) -> *const libc::c_char {
    quote_n(0, arg)
}