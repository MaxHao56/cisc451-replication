unsafe extern "C" fn fnc_readline(mut lil: lil_t, mut argc: size_t,
                                  mut argv: *mut lil_value_t) -> lil_value_t {
    let mut len: size_t = 0 as std::os::raw::c_int as size_t;
    let mut size: size_t = 64 as std::os::raw::c_int as size_t;
    let mut buffer: *mut std::os::raw::c_char = malloc(size) as *mut std::os::raw::c_char;
    let mut ch: std::os::raw::c_schar = 0;
    let mut retval: lil_value_t = 0 as *mut _lil_value_t;
    loop  {
        ch = fgetc(__stdinp) as std::os::raw::c_schar;
        if ch as std::os::raw::c_int == -(1 as std::os::raw::c_int) { break ; }
        if ch as std::os::raw::c_int == '\r' as i32 { continue ; }
        if ch as std::os::raw::c_int == '\n' as i32 { break ; }
        if len < size {
            size =
                (size as
                     std::os::raw::c_ulong).wrapping_add(64 as std::os::raw::c_int as
                                                     std::os::raw::c_ulong) as size_t
                    as size_t;
            buffer =
                realloc(buffer as *mut std::os::raw::c_void, size) as
                    *mut std::os::raw::c_char
        }
        let fresh3 = len;
        len = len.wrapping_add(1);
        *buffer.offset(fresh3 as isize) = ch as std::os::raw::c_char
    }
    buffer =
        realloc(buffer as *mut std::os::raw::c_void,
                len.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong)) as
            *mut std::os::raw::c_char;
    *buffer.offset(len as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
    retval = lil_alloc_string(buffer);
    free(buffer as *mut std::os::raw::c_void);
    return retval;
}