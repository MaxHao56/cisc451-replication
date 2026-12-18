pub unsafe extern "C" fn skip_str_matching(
    str: *const libc::c_char,
    predicate: Option<unsafe extern "C" fn(mcel_t) -> bool>,
    ok: bool,
) -> *mut libc::c_char {
    let mut s: *const libc::c_char = str;
    let mut g: mcel_t = mcel_t { ch: 0, err: 0, len: 0 };
    while !s.is_null() && *s as libc::c_char != 0 as libc::c_char
        && predicate.expect("non-null function pointer")(g) == ok
    {
        g = mcel_scanz(s);
        s = s.offset(g.len as isize);
    }
    s as *mut libc::c_char
}
#[inline]
unsafe extern "C" fn mcel_scanz(mut p: *const libc::c_char) -> mcel_t {
 