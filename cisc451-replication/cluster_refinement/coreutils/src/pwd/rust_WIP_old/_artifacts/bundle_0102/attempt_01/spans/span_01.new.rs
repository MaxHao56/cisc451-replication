unsafe extern "C" fn nth_parent(n: size_t) -> *mut libc::c_char {
    let buf_size = 3 * n;
    let mut buf: *mut libc::c_char = xnmalloc(3, n) as *mut libc::c_char;
    let mut p: *mut libc::c_char = buf;

    for _ in 0..n {
        memcpy(
            p as *mut libc::c_void,
            b"../\0" as *const u8 as *const libc::c_char as *const libc::c_void,
            3,
        );
        p = p.offset(3);
    }

    *p.offset(-1) = '\0' as i32 as libc::c_char;
    return buf;
}
u