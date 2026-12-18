pub unsafe extern "C" fn skip_str_matching(
    mut str: *const libc::c_char,
    mut predicate: Option::<unsafe extern "C" fn(mcel_t) -> bool>,
    mut ok: bool,
) -> *mut libc::c_char {
    let mut s: *const libc::c_char = str;
    let mut g: mcel_t = mcel_t { ch: 0, err: 0, len: 0 };
    while *s as libc::c_int != 0
        && {
            g = mcel_scanz(s);
            predicate.expect("non-null function pointer")(g) as libc::c_int
                == ok as libc::c_int
        }
    {
        s = s.offset(g.len as libc::c_int as isize);
    }
    return s as *mut libc::c_char;
}