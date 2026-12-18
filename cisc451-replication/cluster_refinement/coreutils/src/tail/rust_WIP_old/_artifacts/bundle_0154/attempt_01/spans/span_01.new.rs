unsafe extern "C" fn any_symlinks(mut f: *const File_spec, mut n_files: size_t) -> bool {
    let mut st: stat = stat {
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

    for i in 0..n_files {
        if lstat((*f.offset(i as isize)).name, &mut st) == 0
            && st.st_mode & 0o170000 == 0o120000
        {
            return true;
        }
    }
    false
}
unsafe extern "C" fn any_non_regular_fifo(f: *const File_spec, n_files: size_t) -> bool {
    for i in 0..n_files {
 