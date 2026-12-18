unsafe extern "C" fn record_open_fd(
    mut f: *mut File_spec,
    mut fd: libc::c_int,
    mut size: off_t,
    mut st: *const stat,
    mut blocking: libc::c_int,
) {
    (*f).fd = fd;
    (*f).size = size;
    (*f).mtime = get_stat_mtime(st);
    (*f).dev = (*st).st_dev;
    (*f).ino = (*st).st_ino;
    (*f).mode = (*st).st_mode;
    (*f).blocking = blocking;
    (*f).n_unchanged_stats = 0 as libc::c_int as uintmax_t;
    (*f).ignore = 0 as libc::c_int != 0;
}