unsafe extern "C" fn fremote(
    mut fd: libc::c_int,
    mut name: *const libc::c_char,
) -> bool {
    let mut remote: bool = true;
    let mut buf: statfs = statfs {
        f_type: 0,
        f_bsize: 0,
        f_blocks: 0,
        f_bfree: 0,
        f_bavail: 0,
        f_files: 0,
        f_ffree: 0,
        f_fsid: __fsid_t { __val: [0; 2] },
        f_namelen: 0,
        f_frsize: 0,
        f_flags: 0,
        f_spare: [0; 4],
    };
    let mut err: libc::c_int = fstatfs(fd, &mut buf);
    if err != 0 {
        if *__errno_location() != 38 {
            error(
                0,
                *__errno_location(),
                gettext(
                    b"cannot determine location of %s. reverting to polling\0"
                        as *const u8 as *const libc::c_char,
                ),
                quotearg_style(shell_escape_always_quoting_style, name),
            );
        }
    } else {
        remote = is_local_fs_type(buf.f_type as libc::c_ulong) <= 0;
    }
    return remote;
}
unsafe extern "C" fn recheck(mut f: *mut File_spec, mut blocking: bool) {
    let mut new_stats: stat = stat {
        st_dev: 0,
        st_ino: 0,
        st_mode: 0,
        st_nlink: 0,
        st_uid: 0,
        st_gid: 0,
        st_rdev: 0,
        __pad1: 0,
        st_size: 0,
        st_blksize: 0,
        __pad2: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 2],
    };
    let mut ok: bool = 1 as libc::c_int != 0;
    let mut is_stdin: bool = strcmp(
        (*f).name,
        b"-\0" as *const u8 as *const libc::c_char,
    ) == 0 as libc::c_int;
    let mut was_tailable: bool = (*f).tailable;
    let mut prev_errnum: libc::c_int = (*f).errnum;
    let mut new_file: bool = false;
    let mut fd: libc::c_int = if is_stdin as libc::c_int != 0 {
        0 as libc::c_int
    } else {
        open_safer(
            (*f).name,
            0 as libc::c_int
                | (if blocking as libc::c_int != 0 {
                    0 as libc::c_int
                } else {
                    0o4000 as libc::c_int
 