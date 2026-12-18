pub unsafe extern "C" fn lil_to_boolean(mut val: lil_value_t) -> std::os::raw::c_int {
    let mut s: *const std::os::raw::c_char = lil_to_string(val);
    let mut i: size_t = 0;
    let mut dots: size_t = 0 as std::os::raw::c_int as size_t;
    if *s.offset(0 as std::os::raw::c_int as isize) == 0 { return 0 as std::os::raw::c_int }
    i = 0 as std::os::raw::c_int as size_t;
    while *s.offset(i as isize) != 0 {
        if *s.offset(i as isize) as std::os::raw::c_int != '0' as i32 &&
               *s.offset(i as isize) as std::os::raw::c_int != '.' as i32 {
            return 1 as std::os::raw::c_int
        }
        if *s.offset(i as isize) as std::os::raw::c_int == '.' as i32 {
            if dots != 0 { return 1 as std::os::raw::c_int }
            dots = 1 as std::os::raw::c_int as size_t
        }
        i = i.wrapping_add(1)
    }
    return 0 as std::os::raw::c_int;
}