pub unsafe extern "C" fn argmatch(
    mut arg: *const libc::c_char,
    mut arglist: *const *const libc::c_char,
    mut vallist: *const libc::c_void,
    mut valsize: size_t,
) -> ptrdiff_t {
    let mut i: size_t = 0;
    let mut arglen: size_t = 0;
    let mut matchind: ptrdiff_t = -(1 as libc::c_int) as ptrdiff_t;
    let mut ambiguous: bool = 0 as libc::c_int != 0;
    arglen = strlen(arg);
    i = 0 as libc::c_int as size_t;
    while !(*arglist.offset(i as isize)).is_null() {
        if strncmp(*arglist.offset(i as isize), arg, arglen) == 0 {
            if strlen(*arglist.offset(i as isize)) == arglen {
                return i as ptrdiff_t
            } else if matchind == -(1 as libc::c_int) as libc::c_long {
                matchind = i as ptrdiff_t;
            } else if vallist.is_null()
                || memcmp(
                    (vallist as *const libc::c_char)
                        .offset(valsize.wrapping_mul(matchind as libc::c_ulong) as isize)
                        as *const libc::c_void,
                    (vallist as *const libc::c_char)
                        .offset(valsize.wrapping_mul(i) as isize) as *const libc::c_void,
                    valsize,
                ) != 0
            {
                ambiguous = 1 as libc::c_int != 0;
            }
        }
        i = i.wrapping_add(1);
        i;
    }
    if ambiguous { return -(2 as libc::c_int) as ptrdiff_t } else { return matchind };
}