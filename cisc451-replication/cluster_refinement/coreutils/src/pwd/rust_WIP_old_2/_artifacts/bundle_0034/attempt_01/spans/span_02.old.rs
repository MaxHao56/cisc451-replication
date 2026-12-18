pub unsafe extern "C" fn get_root_dev_ino(mut root_d_i: *mut dev_ino) -> *mut dev_ino {
    let mut statbuf: stat = stat {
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
    if lstat(b"/\0" as *const u8 as *const libc::c_char, &mut statbuf) != 0 {
        return 0 as *mut dev_ino;
    }
    (*root_d_i).st_ino = statbuf.st_ino;
    (*root_d_i).st_dev = statbuf.st_dev;
    return root_d_i;
}