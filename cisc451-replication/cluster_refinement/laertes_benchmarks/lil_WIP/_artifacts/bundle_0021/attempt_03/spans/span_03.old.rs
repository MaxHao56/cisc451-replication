unsafe fn main_0(mut argc: std::os::raw::c_int, mut argv: *mut *const std::os::raw::c_char)
 -> std::os::raw::c_int {
    if argc < 2 as std::os::raw::c_int {
        return repl()
    } else { return nonint(argc, argv) };
}