unsafe extern "C" fn file_name_init() -> *mut file_name {
    let mut p: *mut file_name = xmalloc(
        ::core::mem::size_of::<file_name>() as libc::c_ulong,
    ) as *mut file_name;
    (*p).n_alloc = if 2 * 4096 < 32 * 1024 {
        2 * 4096
    } else {
        32 * 1024
    } as size_t;
    (*p).buf = xmalloc((*p).n_alloc) as *mut libc::c_char;
    (*p).start = (*p).buf.offset(((*p).n_alloc).wrapping_sub(1) as isize);
    *((*p).start) = 0;
    return p;
}
unsafe extern "C" fn file_name_prepend(
    mut p: *mut file_name,
    mut s: *const libc::c_char,
    mut s_len: size_t,
)