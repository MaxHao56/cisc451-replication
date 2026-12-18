unsafe extern "C" fn nth_parent(mut n: size_t) -> *mut libc::c_char {
    let mut buf: *mut libc::c_char = xnmalloc(3 as libc::c_int as size_t, n)
        as *mut libc::c_char;
    let mut p: *mut libc::c_char = buf;
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n {
        memcpy(
            p as *mut libc::c_void,
            b"../\0" as *const u8 as *const libc::c_char as *const libc::c_void,
            3 as libc::c_int as libc::c_ulong,
        );
        p = p.offset(3 as libc::c_int as isize);
        i = i.wrapping_add(1);
        i;
    }
    *p.offset(-(1 as libc::c_int) as isize) = '\0' as i32 as libc::c_char;
    return buf;
}