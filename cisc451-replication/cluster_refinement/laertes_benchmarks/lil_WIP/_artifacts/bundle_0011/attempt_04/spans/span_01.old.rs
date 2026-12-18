unsafe extern "C" fn fnc_repstr(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut from: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut to: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut src: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut sub: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut idx: size_t = 0;
    let mut fromlen: size_t = 0;
    let mut tolen: size_t = 0;
    let mut srclen: size_t = 0;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc < 3 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
    }
    from = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
    to = lil_to_string(*argv.offset(2 as std::os::raw::c_int as isize));
    if *from.offset(0 as std::os::raw::c_int as isize) == 0 {
        return 0 as lil_value_t
    }
    src = strclone(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)));
    srclen = strlen(src);
    fromlen = strlen(from);
    tolen = strlen(to);
    loop  {
        sub = strstr(src, from);
        if sub.is_null() { break ; }
        let mut newsrc: *mut std::os::raw::c_char =
            malloc(srclen.wrapping_sub(fromlen).wrapping_add(tolen).wrapping_add(1
                                                                                     as
                                                                                     std::os::raw::c_int
                                                                                     as
                                                                                     std::os::raw::c_ulong))
                as *mut std::os::raw::c_char;
        idx = sub.offset_from(src) as std::os::raw::c_long as size_t;
        if idx != 0 {
            memcpy(newsrc as *mut std::os::raw::c_void, src as *const std::os::raw::c_void,
                   idx);
        }
        memcpy(newsrc.offset(idx as isize) as *mut std::os::raw::c_void,
               to as *const std::os::raw::c_void, tolen);
        memcpy(newsrc.offset(idx as isize).offset(tolen as isize) as
                   *mut std::os::raw::c_void,
               src.offset(idx as isize).offset(fromlen as isize) as
                   *const std::os::raw::c_void,
               srclen.wrapping_sub(idx).wrapping_sub(fromlen));
        srclen = srclen.wrapping_sub(fromlen).wrapping_add(tolen);
        free(src as *mut std::os::raw::c_void);
        src = newsrc;
        *src.offset(srclen as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char
    }
    r = lil_alloc_string(src);
    free(src as *mut std::os::raw::c_void);
    return r;
}