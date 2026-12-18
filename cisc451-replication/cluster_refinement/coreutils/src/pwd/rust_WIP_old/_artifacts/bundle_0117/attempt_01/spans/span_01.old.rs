unsafe extern "C" fn logical_getcwd() -> *mut libc::c_char {
    let mut st1: stat = stat {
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
    let mut st2: stat = stat {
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
    let mut wd: *mut libc::c_char = getenv(b"PWD\0" as *const u8 as *const libc::c_char);
    let mut p: *mut libc::c_char = 0 as *mut libc::c_char;
    if wd.is_null() || *wd.offset(0 as libc::c_int as isize) as libc::c_int != '/' as i32
    {
        return 0 as *mut libc::c_char;
    }
    p = wd;
    loop {
        p = strstr(p, b"/.\0" as *const u8 as *const libc::c_char);
        if p.is_null() {
            break;
        }
        if *p.offset(2 as libc::c_int as isize) == 0
            || *p.offset(2 as libc::c_int as isize) as libc::c_int == '/' as i32
            || *p.offset(2 as libc::c_int as isize) as libc::c_int == '.' as i32
                && (*p.offset(3 as libc::c_int as isize) == 0
                    || *p.offset(3 as libc::c_int as isize) as libc::c_int == '/' as i32)
        {
            return 0 as *mut libc::c_char;
        }
        p = p.offset(1);
        p;
    }
    if stat(wd, &mut st1) == 0 as libc::c_int
        && stat(b".\0" as *const u8 as *const libc::c_char, &mut st2) == 0 as libc::c_int
        && psame_inode(&mut st1, &mut st2) as libc::c_int != 0
    {
        return wd;
    }
    return 0 as *mut libc::c_char;
}