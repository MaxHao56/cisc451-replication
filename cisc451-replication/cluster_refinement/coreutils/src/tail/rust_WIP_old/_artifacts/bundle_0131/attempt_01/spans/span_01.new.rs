pub unsafe extern "C" fn iopoll_input_ok(fdin: libc::c_int) -> bool {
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
    let always_ready: bool = fstat(fdin, &mut st) == 0
        && (st.st_mode & 0o170000 == 0o100000 || st.st_mode & 0o170000 == 0o60000);
    !always_ready
}
#[no_mangle]
pub unsafe extern "C" fn iopoll_output_ok(fdout: libc::c_int) -> bool {
 