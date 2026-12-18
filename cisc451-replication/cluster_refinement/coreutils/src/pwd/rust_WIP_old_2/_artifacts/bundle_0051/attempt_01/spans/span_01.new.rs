unsafe extern "C" fn nth_parent(n: size_t) -> *mut libc::c_char {
    let mut buf = xnmalloc(3, n) as *mut libc::c_char;
    let mut p = buf;
    let mut i = 0;
    while i < n {
        memcpy(
            p as *mut libc::c_void,
            b"../\0".as_ptr() as *const libc::c_void,
            3,
        );
        p = p.offset(3);
        i = i.wrapping_add(1);
    }
    *p.offset(-1) = 0;
    buf
}
unsafe extern "C" fn find_dir_entry(
 