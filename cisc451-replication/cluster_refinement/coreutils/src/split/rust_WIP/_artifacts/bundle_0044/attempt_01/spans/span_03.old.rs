pub unsafe extern "C" fn str2sig(
    mut signame: *const libc::c_char,
    mut signum: *mut libc::c_int,
) -> libc::c_int {
    *signum = str2signum(signame);
    return if *signum < 0 as libc::c_int {
        -(1 as libc::c_int)
    } else {
        0 as libc::c_int
    };
}