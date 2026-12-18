unsafe extern "C" fn __argmatch_die() {
    usage(1 as libc::c_int);
}