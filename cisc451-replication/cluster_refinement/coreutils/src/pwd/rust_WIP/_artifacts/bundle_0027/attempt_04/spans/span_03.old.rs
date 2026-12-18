unsafe extern "C" fn file_name_prepend(
    mut p: *mut file_name,
    mut s: *const libc::c_char,
    mut s_len: size_t,
) {
    let mut n_free: size_t = ((*p).start).offset_from((*p).buf) as libc::c_long
        as size_t;
    if n_free < (1 as libc::c_int as libc::c_ulong).wrapping_add(s_len) {
        let mut half: size_t = ((*p).n_alloc)
            .wrapping_add(1 as libc::c_int as libc::c_ulong)
            .wrapping_add(s_len);
        let mut q: *mut libc::c_char = xnmalloc(2 as libc::c_int as size_t, half)
            as *mut libc::c_char;
        let mut n_used: size_t = ((*p).n_alloc).wrapping_sub(n_free);
        (*p)
            .start = q
            .offset((2 as libc::c_int as libc::c_ulong).wrapping_mul(half) as isize)
            .offset(-(n_used as isize));
        memcpy(
            (*p).start as *mut libc::c_void,
            ((*p).buf).offset(n_free as isize) as *const libc::c_void,
            n_used,
        );
        free((*p).buf as *mut libc::c_void);
        (*p).buf = q;
        (*p).n_alloc = (2 as libc::c_int as libc::c_ulong).wrapping_mul(half);
    }
    (*p)
        .start = ((*p).start)
        .offset(-((1 as libc::c_int as libc::c_ulong).wrapping_add(s_len) as isize));
    *((*p).start).offset(0 as libc::c_int as isize) = '/' as i32 as libc::c_char;
    memcpy(
        ((*p).start).offset(1 as libc::c_int as isize) as *mut libc::c_void,
        s as *const libc::c_void,
        s_len,
    );
}