pub unsafe extern "C" fn skip_buf_matching(
    mut buf: *const libc::c_char,
    mut lim: *const libc::c_char,
    mut predicate: Option<unsafe extern "C" fn(mcel_t) -> bool>,
    mut ok: bool,
) -> *mut libc::c_char {
    let mut s: *const libc::c_char = buf;
    let mut g: mcel_t = mcel_t { ch: 0, err: 0, len: 0 };
    while s < lim
        && predicate
            .expect("non-null function pointer")(mcel_scan(s, lim))
            == ok
    {
        g = mcel_scan(s, lim);
        s = s.offset(g.len as isize);
    }
    s as *mut libc::c_char
}
#