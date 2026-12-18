unsafe extern "C" fn skip_spaces(mut lil: lil_t) {
    while (*lil).head < (*lil).clen {
        if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
               '#' as i32 {
            if *(*lil).code.offset((*lil).head.wrapping_add(1 as std::os::raw::c_int
                                                                as
                                                                std::os::raw::c_ulong)
                                       as isize) as std::os::raw::c_int == '#' as i32
                   &&
                   *(*lil).code.offset((*lil).head.wrapping_add(2 as
                                                                    std::os::raw::c_int
                                                                    as
                                                                    std::os::raw::c_ulong)
                                           as isize) as std::os::raw::c_int !=
                       '#' as i32 {
                (*lil).head =
                    ((*lil).head as
                         std::os::raw::c_ulong).wrapping_add(2 as std::os::raw::c_int as
                                                         std::os::raw::c_ulong) as
                        size_t as size_t;
                while (*lil).head < (*lil).clen {
                    if *(*lil).code.offset((*lil).head as isize) as
                           std::os::raw::c_int == '#' as i32 &&
                           *(*lil).code.offset((*lil).head.wrapping_add(1 as
                                                                            std::os::raw::c_int
                                                                            as
                                                                            std::os::raw::c_ulong)
                                                   as isize) as std::os::raw::c_int ==
                               '#' as i32 &&
                           *(*lil).code.offset((*lil).head.wrapping_add(2 as
                                                                            std::os::raw::c_int
                                                                            as
                                                                            std::os::raw::c_ulong)
                                                   as isize) as std::os::raw::c_int !=
                               '#' as i32 {
                        (*lil).head =
                            ((*lil).head as
                                 std::os::raw::c_ulong).wrapping_add(2 as std::os::raw::c_int
                                                                 as
                                                                 std::os::raw::c_ulong)
                                as size_t as size_t;
                        break ;
                    } else { (*lil).head = (*lil).head.wrapping_add(1) }
                }
            } else {
                while (*lil).head < (*lil).clen && ateol(lil) == 0 {
                    (*lil).head = (*lil).head.wrapping_add(1)
                }
            }
        } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                      '\\' as i32 &&
                      (*(*lil).code.offset((*lil).head.wrapping_add(1 as
                                                                        std::os::raw::c_int
                                                                        as
                                                                        std::os::raw::c_ulong)
                                               as isize) as std::os::raw::c_int ==
                           '\r' as i32 ||
                           *(*lil).code.offset((*lil).head.wrapping_add(1 as
                                                                            std::os::raw::c_int
                                                                            as
                                                                            std::os::raw::c_ulong)
                                                   as isize) as std::os::raw::c_int ==
                               '\n' as i32) {
            (*lil).head = (*lil).head.wrapping_add(1);
            while (*lil).head < (*lil).clen && ateol(lil) != 0 {
                (*lil).head = (*lil).head.wrapping_add(1)
            }
        } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                      '\r' as i32 ||
                      *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                          == '\n' as i32 {
            if !((*lil).ignoreeol != 0) { break ; }
            (*lil).head = (*lil).head.wrapping_add(1)
        } else {
            if !(isspace(*(*lil).code.offset((*lil).head as isize) as
                             std::os::raw::c_int) != 0) {
                break ;
            }
            (*lil).head = (*lil).head.wrapping_add(1)
        }
    };
}