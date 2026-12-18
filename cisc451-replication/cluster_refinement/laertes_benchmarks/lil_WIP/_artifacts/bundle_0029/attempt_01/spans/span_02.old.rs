unsafe extern "C" fn needs_escape(mut str: *const std::os::raw::c_char)
 -> std::os::raw::c_int {
    let mut i: size_t = 0;
    if str.is_null() || *str.offset(0 as std::os::raw::c_int as isize) == 0 {
        return 1 as std::os::raw::c_int
    }
    i = 0 as std::os::raw::c_int as size_t;
    while *str.offset(i as isize) != 0 {
        if ispunct(*str.offset(i as isize) as std::os::raw::c_int) != 0 ||
               isspace(*str.offset(i as isize) as std::os::raw::c_int) != 0 {
            return 1 as std::os::raw::c_int
        }
        i = i.wrapping_add(1)
    }
    return 0 as std::os::raw::c_int;
}