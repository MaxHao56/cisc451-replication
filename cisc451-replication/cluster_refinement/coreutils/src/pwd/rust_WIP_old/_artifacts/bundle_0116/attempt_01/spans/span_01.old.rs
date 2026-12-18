unsafe extern "C" fn file_name_init() -> *mut file_name {
    let mut p: *mut file_name = xmalloc(
        ::core::mem::size_of::<file_name>() as libc::c_ulong,
    ) as *mut file_name;
    (*p)
        .n_alloc = (if (2 as libc::c_int * 4096 as libc::c_int)
        < 32 as libc::c_int * 1024 as libc::c_int
    {
        2 as libc::c_int * 4096 as libc::c_int
    } else {
        32 as libc::c_int * 1024 as libc::c_int
    }) as size_t;
    (*p).buf = xmalloc((*p).n_alloc) as *mut libc::c_char;
    (*p)
        .start = ((*p).buf)
        .offset(((*p).n_alloc).wrapping_sub(1 as libc::c_int as libc::c_ulong) as isize);
    *((*p).start).offset(0 as libc::c_int as isize) = '\0' as i32 as libc::c_char;
    return p;
}