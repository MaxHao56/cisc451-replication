pub unsafe extern "C" fn str2sig(
    signame: *const libc::c_char,
    signum: *mut libc::c_int,
) -> libc::c_int {
    *signum = str2signum(signame);
    if *signum < 0 {
        -1
    } else {
        0
    }
}