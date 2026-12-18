pub unsafe extern "C" fn argmatch_exact(
    mut arg: *const libc::c_char,
    mut arglist: *const *const libc::c_char,
) -> ptrdiff_t {
    let mut i: size_t = 0;
    i = 0 as libc::c_int as size_t;
    while !(*arglist.offset(i as isize)).is_null() {
        if strcmp(*arglist.offset(i as isize), arg) == 0 {
            return i as ptrdiff_t;
        }
        i = i.wrapping_add(1);
        i;
    }
    return -(1 as libc::c_int) as ptrdiff_t;
}