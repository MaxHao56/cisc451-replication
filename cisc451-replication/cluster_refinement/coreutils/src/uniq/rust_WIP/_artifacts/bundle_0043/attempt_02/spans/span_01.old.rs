unsafe extern "C" fn find_field(
    mut line: *const linebuffer,
    mut plen: *mut idx_t,
) -> *mut libc::c_char {
    let mut lp: *mut libc::c_char = (*line).buffer;
    let mut lim: *const libc::c_char = lp
        .offset((*line).length as isize)
        .offset(-(1 as libc::c_int as isize));
    let mut i: idx_t = skip_fields;
    while (0 as libc::c_int as libc::c_long) < i && lp < lim as *mut libc::c_char {
        lp = skip_buf_matching(
            lp,
            lim,
            Some(newline_or_blank as unsafe extern "C" fn(mcel_t) -> bool),
            1 as libc::c_int != 0,
        );
        lp = skip_buf_matching(
            lp,
            lim,
            Some(newline_or_blank as unsafe extern "C" fn(mcel_t) -> bool),
            0 as libc::c_int != 0,
        );
        i -= 1;
        i;
    }
    let mut i_0: idx_t = skip_chars;
    while (0 as libc::c_int as libc::c_long) < i_0 && lp < lim as *mut libc::c_char {
        lp = lp.offset((mcel_scan(lp, lim)).len as libc::c_int as isize);
        i_0 -= 1;
        i_0;
    }
    let mut len: idx_t = 0;
    if lim.offset_from(lp) as libc::c_long <= check_chars {
        len = lim.offset_from(lp) as libc::c_long;
    } else if __ctype_get_mb_cur_max() <= 1 as libc::c_int as libc::c_ulong {
        len = check_chars;
    } else {
        let mut ep: *mut libc::c_char = lp;
        let mut i_1: idx_t = check_chars;
        while (0 as libc::c_int as libc::c_long) < i_1 && lp < lim as *mut libc::c_char {
            ep = ep.offset((mcel_scan(lp, lim)).len as libc::c_int as isize);
            i_1 -= 1;
            i_1;
        }
        len = ep.offset_from(lp) as libc::c_long;
    }
    *plen = len;
    return lp;
}