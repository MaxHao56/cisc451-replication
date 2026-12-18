unsafe extern "C" fn find_dir_entry(
    dot_sb: *mut stat,
    file_name: *mut file_name,
    parent_height: size_t,
) {
    let mut dirp: *mut DIR = std::ptr::null_mut();
    let mut fd: libc::c_int = 0;
    let mut parent_sb: stat = stat {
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
    let mut use_lstat: bool = false;
    let mut found: bool = false;
    dirp = opendir(b"..\0" as *const u8 as *const libc::c_char);
    if dirp.is_null() {
        if false {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"cannot open directory %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"cannot open directory %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"cannot open directory %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
        };
    }
    fd = dirfd(dirp);
    if (if 0 <= fd {
        fchdir(fd)
    } else {
        chdir(b"..\0" as *const u8 as *const libc::c_char)
    }) < 0
    {
        if false {
            error(
                1,
                *__errno_location(),
                gettext(b"failed to chdir to %s\0" as *const u8 as *const libc::c_char),
                quote(nth_parent(parent_height)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"failed to chdir to %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"failed to chdir to %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
        };
    }
    if (if 0 <= fd {
        fstat(fd, &mut parent_sb)
    } else {
        stat(b".\0" as *const u8 as *const libc::c_char, &mut parent_sb)
    }) < 0
    {
        if false {
            error(
                1,
                *__errno_location(),
                gettext(b"failed to stat %s\0" as *const u8 as *const libc::c_char),
                quote(nth_parent(parent_height)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"failed to stat %s\0" as *const u8 as *const libc::c_char),
                quote(nth_parent(parent_height)),
            );
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"failed to stat %s\0" as *const u8 as *const libc::c_char),
                quote(nth_parent(parent_height)),
            );
        };
    }
    use_lstat = parent_sb.st_dev != (*dot_sb).st_dev;
    found = false;
    loop {
        let mut dp: *const dirent = std::ptr::null();
        let mut ent_sb: stat = stat {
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
        let mut ino: ino_t = 0;
        *__errno_location() = 0;
        dp = readdir_ignoring_dot_and_dotdot(dirp);
        if dp.is_null() {
            if *__errno_location() != 0 {
                let mut e: libc::c_int = *__errno_location();
                closedir(dirp);
                *__errno_location() = e;
                dirp = std::ptr::null_mut();
            }
            break;
        } else {
            ino = (*dp).d_ino;
            if ino == NOT_AN_INODE_NUMBER as libc::c_int as libc::c_ulong
                || use_lstat
            {
                if lstat(((*dp).d_name).as_ptr(), &mut ent_sb) < 0 {
                    continue;
                }
                ino = ent_sb.st_ino;
            }
            if ino != (*dot_sb).st_ino {
                continue;
            }
            if !(!use_lstat || ent_sb.st_dev == (*dot_sb).st_dev) {
                continue;
            }
            file_name_prepend(
                file_name,
                ((*dp).d_name).as_ptr(),
                strlen(((*dp).d_name).as_ptr()),
            );
            found = true;
            break;
        }
    }
    if dirp.is_null() || closedir(dirp) != 0 {
        if false {
            error(
                1,
                *__errno_location(),
                gettext(b"reading directory %s\0" as *const u8 as *const libc::c_char),
                quote(nth_parent(parent_height)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"reading directory %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(
                    b"reading directory %s\0" as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
        };
    }
    if !found {
        if false {
            error(
                1,
                0,
                gettext(
                    b"couldn't find directory entry in %s with matching i-node\0"
                        as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                0,
                gettext(
                    b"couldn't find directory entry in %s with matching i-node\0"
                        as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                0,
                gettext(
                    b"couldn't find directory entry in %s with matching i-node\0"
                        as *const u8 as *const libc::c_char,
                ),
                quote(nth_parent(parent_height)),
            );
        };
    }
    *dot_sb = parent_sb;
}
unsafe extern "C" fn robust_getcwd(mut file_name: *mut file_name) {
    let mut height: size_t = 1 as libc::c_int as size_t;
    let mut dev_ino_buf: dev_ino = dev_ino { st_ino: 0, st_dev: 0 };
    let mut root_dev_ino: *mut dev_ino = get_root_dev_ino(&mut dev_ino_buf);
    let mut dot_sb: stat = stat {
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
    if root_dev_ino.is_null() {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                *__errno_location(),
                gettext(
                    b"failed to get attributes of %s\0" as *const u8
                        as *const libc::c_char,
                ),
                quotearg_style(
                    shell_escape_always_quoting_style,
                    b"/\0" as *const u8 as *const libc::c_char,
                ),
            );
            if 1 as libc::c_int != 0 as libc::c_int {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = 1 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"failed to get attributes of %s\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(
                        shell_escape_always_quoting_style,
                        b"/\0" as *const u8 as *const libc::c_char,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = 1 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"failed to get attributes of %s\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(
 