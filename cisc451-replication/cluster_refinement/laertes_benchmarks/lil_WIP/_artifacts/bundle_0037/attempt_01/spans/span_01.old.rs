unsafe extern "C" fn real_trim(mut str: *const std::os::raw::c_char,
                               mut chars: *const std::os::raw::c_char,
                               mut left: std::os::raw::c_int, mut right: std::os::raw::c_int)
 -> lil_value_t {
    let mut base: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut r: lil_value_t = 0 as lil_value_t;
    if left != 0 {
        while *str.offset(base as isize) as std::os::raw::c_int != 0 &&
                  !strchr(chars,
                          *str.offset(base as isize) as std::os::raw::c_int).is_null()
              {
            base += 1
        }
        if right == 0 {
            r =
                lil_alloc_string(if *str.offset(base as isize) as std::os::raw::c_int
                                        != 0 {
                                     str.offset(base as isize)
                                 } else { 0 as *const std::os::raw::c_char })
        }
    }
    if right != 0 {
        let mut len: size_t = 0;
        let mut s: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
        s = strclone(str.offset(base as isize));
        len = strlen(s);
        while len != 0 &&
                  !strchr(chars,
                          *s.offset(len.wrapping_sub(1 as std::os::raw::c_int as
                                                         std::os::raw::c_ulong) as
                                        isize) as std::os::raw::c_int).is_null() {
            len = len.wrapping_sub(1)
        }
        *s.offset(len as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
        r = lil_alloc_string(s);
        free(s as *mut std::os::raw::c_void);
    }
    return r;
}