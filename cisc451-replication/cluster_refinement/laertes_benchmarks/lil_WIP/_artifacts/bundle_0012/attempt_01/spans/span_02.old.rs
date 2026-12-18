unsafe extern "C" fn next_word(mut lil: lil_t) -> lil_value_t {
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut start: size_t = 0;
    skip_spaces(lil);
    if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int == '$' as i32
       {
        val = get_dollarpart(lil)
    } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                  '{' as i32 {
        let mut cnt: size_t = 1 as std::os::raw::c_int as size_t;
        (*lil).head = (*lil).head.wrapping_add(1);
        val = alloc_value(0 as *const std::os::raw::c_char);
        while (*lil).head < (*lil).clen {
            if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                   '{' as i32 {
                (*lil).head = (*lil).head.wrapping_add(1);
                cnt = cnt.wrapping_add(1);
                lil_append_char(val, '{' as i32 as std::os::raw::c_char);
            } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                          == '}' as i32 {
                (*lil).head = (*lil).head.wrapping_add(1);
                cnt = cnt.wrapping_sub(1);
                if cnt == 0 as std::os::raw::c_int as std::os::raw::c_ulong { break ; }
                lil_append_char(val, '}' as i32 as std::os::raw::c_char);
            } else {
                let fresh17 = (*lil).head;
                (*lil).head = (*lil).head.wrapping_add(1);
                lil_append_char(val, *(*lil).code.offset(fresh17 as isize));
            }
        }
    } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                  '[' as i32 {
        val = get_bracketpart(lil)
    } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                  '\"' as i32 ||
                  *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                      '\'' as i32 {
        let fresh18 = (*lil).head;
        (*lil).head = (*lil).head.wrapping_add(1);
        let mut sc: std::os::raw::c_char = *(*lil).code.offset(fresh18 as isize);
        val = alloc_value(0 as *const std::os::raw::c_char);
        while (*lil).head < (*lil).clen {
            if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                   '[' as i32 ||
                   *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                       '$' as i32 {
                let mut tmp: lil_value_t =
                    if *(*lil).code.offset((*lil).head as isize) as
                           std::os::raw::c_int == '$' as i32 {
                        get_dollarpart(lil)
                    } else { get_bracketpart(lil) };
                lil_append_val(val, tmp);
                lil_free_value(tmp);
                (*lil).head = (*lil).head.wrapping_sub(1)
                /* avoid skipping the char below */
            } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                          == '\\' as i32 {
                (*lil).head = (*lil).head.wrapping_add(1);
                match *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                    {
                    98 => {
                        lil_append_char(val, '\u{8}' as i32 as std::os::raw::c_char);
                    }
                    116 => {
                        lil_append_char(val, '\t' as i32 as std::os::raw::c_char);
                    }
                    110 => {
                        lil_append_char(val, '\n' as i32 as std::os::raw::c_char);
                    }
                    118 => {
                        lil_append_char(val, '\u{b}' as i32 as std::os::raw::c_char);
                    }
                    102 => {
                        lil_append_char(val, '\u{c}' as i32 as std::os::raw::c_char);
                    }
                    114 => {
                        lil_append_char(val, '\r' as i32 as std::os::raw::c_char);
                    }
                    48 => {
                        lil_append_char(val,
                                        0 as std::os::raw::c_int as std::os::raw::c_char);
                    }
                    97 => {
                        lil_append_char(val, '\u{7}' as i32 as std::os::raw::c_char);
                    }
                    99 => {
                        lil_append_char(val, '}' as i32 as std::os::raw::c_char);
                    }
                    111 => {
                        lil_append_char(val, '{' as i32 as std::os::raw::c_char);
                    }
                    _ => {
                        lil_append_char(val,
                                        *(*lil).code.offset((*lil).head as
                                                                isize));
                    }
                }
            } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                          == sc as std::os::raw::c_int {
                (*lil).head = (*lil).head.wrapping_add(1);
                break ;
            } else {
                lil_append_char(val,
                                *(*lil).code.offset((*lil).head as isize));
            }
            (*lil).head = (*lil).head.wrapping_add(1)
        }
    } else {
        start = (*lil).head;
        while (*lil).head < (*lil).clen &&
                  isspace(*(*lil).code.offset((*lil).head as isize) as
                              std::os::raw::c_int) == 0 &&
                  islilspecial(*(*lil).code.offset((*lil).head as isize)) == 0
              {
            (*lil).head = (*lil).head.wrapping_add(1)
        }
        val =
            alloc_value_len((*lil).code.offset(start as isize),
                            (*lil).head.wrapping_sub(start))
    }
    return if !val.is_null() {
               val
           } else { alloc_value(0 as *const std::os::raw::c_char) };
}