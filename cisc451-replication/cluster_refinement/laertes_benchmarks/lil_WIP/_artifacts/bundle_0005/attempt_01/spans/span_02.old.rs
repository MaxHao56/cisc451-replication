pub unsafe extern "C" fn lil_embedded(mut lil: lil_t,
                                      mut code: *const std::os::raw::c_char,
                                      mut flags: std::os::raw::c_uint)
 -> *mut std::os::raw::c_char {
    let mut prev_embed: *mut std::os::raw::c_char = (*lil).embed;
    let mut prev_embedlen: size_t = (*lil).embedlen;
    let mut prev_write: lil_callback_proc_t =
        (*lil).callback[1 as std::os::raw::c_int as usize];
    let mut lilcode: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut lilcodelen: size_t = 0 as std::os::raw::c_int as size_t;
    let mut cont: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut contlen: size_t = 0 as std::os::raw::c_int as size_t;
    let mut head: size_t = 0 as std::os::raw::c_int as size_t;
    let mut codelen: size_t = strlen(code);
    let mut result: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    (*lil).callback[1 as std::os::raw::c_int as usize] =
        ::std::mem::transmute::<Option<unsafe extern "C" fn(_: lil_t,
                                                            _:
                                                                *const std::os::raw::c_char)
                                           -> ()>,
                                lil_callback_proc_t>(Some(fnc_embed_write as
                                                              unsafe extern "C" fn(_:
                                                                                       lil_t,
                                                                                   _:
                                                                                       *const std::os::raw::c_char)
                                                                  -> ()));
    (*lil).embed = 0 as *mut std::os::raw::c_char;
    (*lil).embedlen = 0 as std::os::raw::c_int as size_t;
    while head < codelen {
        if head < codelen.wrapping_sub(4 as std::os::raw::c_int as std::os::raw::c_ulong) &&
               *code.offset(head as isize) as std::os::raw::c_int == '<' as i32 &&
               *code.offset(head.wrapping_add(1 as std::os::raw::c_int as
                                                  std::os::raw::c_ulong) as isize) as
                   std::os::raw::c_int == '?' as i32 &&
               *code.offset(head.wrapping_add(2 as std::os::raw::c_int as
                                                  std::os::raw::c_ulong) as isize) as
                   std::os::raw::c_int == 'l' as i32 &&
               *code.offset(head.wrapping_add(3 as std::os::raw::c_int as
                                                  std::os::raw::c_ulong) as isize) as
                   std::os::raw::c_int == 'i' as i32 &&
               *code.offset(head.wrapping_add(4 as std::os::raw::c_int as
                                                  std::os::raw::c_ulong) as isize) as
                   std::os::raw::c_int == 'l' as i32 {
            head =
                (head as
                     std::os::raw::c_ulong).wrapping_add(5 as std::os::raw::c_int as
                                                     std::os::raw::c_ulong) as size_t
                    as size_t;
            if contlen != 0 {
                lilcode =
                    realloc(lilcode as *mut std::os::raw::c_void,
                            lilcodelen.wrapping_add(contlen).wrapping_add(10
                                                                              as
                                                                              std::os::raw::c_int
                                                                              as
                                                                              std::os::raw::c_ulong))
                        as *mut std::os::raw::c_char;
                memcpy(lilcode.offset(lilcodelen as isize) as
                           *mut std::os::raw::c_void,
                       b"\nwrite {\x00" as *const u8 as *const std::os::raw::c_char as
                           *const std::os::raw::c_void,
                       8 as std::os::raw::c_int as std::os::raw::c_ulong);
                memcpy(lilcode.offset(lilcodelen as
                                          isize).offset(8 as std::os::raw::c_int as
                                                            isize) as
                           *mut std::os::raw::c_void, cont as *const std::os::raw::c_void,
                       contlen);
                *lilcode.offset(lilcodelen.wrapping_add(contlen).wrapping_add(8
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  std::os::raw::c_ulong)
                                    as isize) = '}' as i32 as std::os::raw::c_char;
                *lilcode.offset(lilcodelen.wrapping_add(contlen).wrapping_add(9
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  std::os::raw::c_ulong)
                                    as isize) = '\n' as i32 as std::os::raw::c_char;
                lilcodelen =
                    (lilcodelen as
                         std::os::raw::c_ulong).wrapping_add(contlen.wrapping_add(10
                                                                              as
                                                                              std::os::raw::c_int
                                                                              as
                                                                              std::os::raw::c_ulong))
                        as size_t as size_t;
                free(cont as *mut std::os::raw::c_void);
                cont = 0 as *mut std::os::raw::c_char;
                contlen = 0 as std::os::raw::c_int as size_t
            }
            while head < codelen {
                if head <
                       codelen.wrapping_sub(1 as std::os::raw::c_int as std::os::raw::c_ulong)
                       &&
                       *code.offset(head as isize) as std::os::raw::c_int ==
                           '?' as i32 &&
                       *code.offset(head.wrapping_add(1 as std::os::raw::c_int as
                                                          std::os::raw::c_ulong) as
                                        isize) as std::os::raw::c_int == '>' as i32 {
                    head =
                        (head as
                             std::os::raw::c_ulong).wrapping_add(2 as std::os::raw::c_int as
                                                             std::os::raw::c_ulong) as
                            size_t as size_t;
                    break ;
                } else {
                    lilcode =
                        realloc(lilcode as *mut std::os::raw::c_void,
                                lilcodelen.wrapping_add(1 as std::os::raw::c_int as
                                                            std::os::raw::c_ulong)) as
                            *mut std::os::raw::c_char;
                    let fresh20 = head;
                    head = head.wrapping_add(1);
                    let fresh21 = lilcodelen;
                    lilcodelen = lilcodelen.wrapping_add(1);
                    *lilcode.offset(fresh21 as isize) =
                        *code.offset(fresh20 as isize)
                }
            }
            lilcode =
                realloc(lilcode as *mut std::os::raw::c_void,
                        lilcodelen.wrapping_add(1 as std::os::raw::c_int as
                                                    std::os::raw::c_ulong)) as
                    *mut std::os::raw::c_char;
            let fresh22 = lilcodelen;
            lilcodelen = lilcodelen.wrapping_add(1);
            *lilcode.offset(fresh22 as isize) = '\n' as i32 as std::os::raw::c_char
        } else if *code.offset(head as isize) as std::os::raw::c_int == '{' as i32 ||
                      *code.offset(head as isize) as std::os::raw::c_int == '}' as i32
         {
            cont =
                realloc(cont as *mut std::os::raw::c_void,
                        contlen.wrapping_add(6 as std::os::raw::c_int as
                                                 std::os::raw::c_ulong)) as
                    *mut std::os::raw::c_char;
            let fresh23 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh23 as isize) = '}' as i32 as std::os::raw::c_char;
            let fresh24 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh24 as isize) = '\"' as i32 as std::os::raw::c_char;
            let fresh25 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh25 as isize) = '\\' as i32 as std::os::raw::c_char;
            if *code.offset(head as isize) as std::os::raw::c_int == '{' as i32 {
                let fresh26 = contlen;
                contlen = contlen.wrapping_add(1);
                *cont.offset(fresh26 as isize) = 'o' as i32 as std::os::raw::c_char
            } else {
                let fresh27 = contlen;
                contlen = contlen.wrapping_add(1);
                *cont.offset(fresh27 as isize) = 'c' as i32 as std::os::raw::c_char
            }
            let fresh28 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh28 as isize) = '\"' as i32 as std::os::raw::c_char;
            let fresh29 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh29 as isize) = '{' as i32 as std::os::raw::c_char;
            head = head.wrapping_add(1)
        } else {
            cont =
                realloc(cont as *mut std::os::raw::c_void,
                        contlen.wrapping_add(1 as std::os::raw::c_int as
                                                 std::os::raw::c_ulong)) as
                    *mut std::os::raw::c_char;
            let fresh30 = head;
            head = head.wrapping_add(1);
            let fresh31 = contlen;
            contlen = contlen.wrapping_add(1);
            *cont.offset(fresh31 as isize) = *code.offset(fresh30 as isize)
        }
    }
    if contlen != 0 {
        lilcode =
            realloc(lilcode as *mut std::os::raw::c_void,
                    lilcodelen.wrapping_add(contlen).wrapping_add(10 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      std::os::raw::c_ulong))
                as *mut std::os::raw::c_char;
        memcpy(lilcode.offset(lilcodelen as isize) as *mut std::os::raw::c_void,
               b"\nwrite {\x00" as *const u8 as *const std::os::raw::c_char as
                   *const std::os::raw::c_void, 8 as std::os::raw::c_int as std::os::raw::c_ulong);
        memcpy(lilcode.offset(lilcodelen as
                                  isize).offset(8 as std::os::raw::c_int as isize) as
                   *mut std::os::raw::c_void, cont as *const std::os::raw::c_void, contlen);
        *lilcode.offset(lilcodelen.wrapping_add(contlen).wrapping_add(8 as
                                                                          std::os::raw::c_int
                                                                          as
                                                                          std::os::raw::c_ulong)
                            as isize) = '}' as i32 as std::os::raw::c_char;
        *lilcode.offset(lilcodelen.wrapping_add(contlen).wrapping_add(9 as
                                                                          std::os::raw::c_int
                                                                          as
                                                                          std::os::raw::c_ulong)
                            as isize) = '\n' as i32 as std::os::raw::c_char;
        lilcodelen =
            (lilcodelen as
                 std::os::raw::c_ulong).wrapping_add(contlen.wrapping_add(10 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      std::os::raw::c_ulong))
                as size_t as size_t;
        free(cont as *mut std::os::raw::c_void);
    }
    lilcode =
        realloc(lilcode as *mut std::os::raw::c_void,
                lilcodelen.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong)) as
            *mut std::os::raw::c_char;
    *lilcode.offset(lilcodelen as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
    lil_free_value(lil_parse(lil, lilcode, 0 as std::os::raw::c_int as size_t,
                             1 as std::os::raw::c_int));
    free(lilcode as *mut std::os::raw::c_void);
    result =
        if !(*lil).embed.is_null() {
            (*lil).embed
        } else { strclone(b"\x00" as *const u8 as *const std::os::raw::c_char) };
    (*lil).embed = prev_embed;
    (*lil).embedlen = prev_embedlen;
    (*lil).callback[1 as std::os::raw::c_int as usize] = prev_write;
    return result;
}