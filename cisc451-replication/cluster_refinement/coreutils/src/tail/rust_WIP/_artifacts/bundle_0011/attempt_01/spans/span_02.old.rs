unsafe extern "C" fn die_pipe() {
    raise(13 as libc::c_int);
    exit(1 as libc::c_int);
}