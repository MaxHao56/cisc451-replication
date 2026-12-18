pub unsafe extern "C" fn argmatch_exact(
    arg: *const libc::c_char,
    arglist: *const *const libc::c_char,
) -> ptrdiff_t {
    let mut i: usize = 0;
    while !(*arglist.offset(i as isize)).is_null() {
        if strcmp(*arglist.offset(i as isize), arg) == 0 {
            return i as ptrdiff_t;
        }
        i = i.wrapping_add(1);
    }
    return -1;
}
#[no_mangle]
p