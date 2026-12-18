pub unsafe extern "C" fn argmatch(
    arg: *const libc::c_char,
    arglist: *const *const libc::c_char,
    vallist: *const libc::c_void,
    valsize: size_t,
) -> ptrdiff_t {
    let mut i: size_t = 0;
    let mut arglen: size_t = 0;
    let mut matchind: ptrdiff_t = -1;
    let mut ambiguous: bool = false;
    arglen = strlen(arg);
    i = 0;
    while !(*arglist.offset(i as isize)).is_null() {
        if strncmp(*arglist.offset(i as isize), arg, arglen) == 0 {
            if strlen(*arglist.offset(i as isize)) == arglen {
                return i as ptrdiff_t;
            } else if matchind == -1 {
                matchind = i as ptrdiff_t;
            } else if vallist.is_null()
                || memcmp(
                    (vallist as *const libc::c_char).offset(valsize.wrapping_mul(matchind as size_t) as isize)
                        as *const libc::c_void,
                    (vallist as *const libc::c_char).offset(valsize.wrapping_mul(i) as isize) as *const libc::c_void,
                    valsize,
                ) != 0
            {
                ambiguous = true;
            }
        }
        i = i.wrapping_add(1);
    }
    if ambiguous {
        return -2;
    } else {
        return matchind;
 