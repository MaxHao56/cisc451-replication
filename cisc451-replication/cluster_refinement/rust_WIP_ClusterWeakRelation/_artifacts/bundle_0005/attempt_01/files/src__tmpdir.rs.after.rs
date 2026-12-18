use ::libc;
extern "C" {
    fn secure_getenv(__name: *const libc::c_char) -> *mut libc::c_char;
    fn memcpy(
        _: *mut libc::c_void,
        _: *const libc::c_void,
        _: libc::c_ulong,
    ) -> *mut libc::c_void;
    fn strcmp(_: *const libc::c_char, _: *const libc::c_char) -> libc::c_int;
    fn strlen(_: *const libc::c_char) -> libc::c_ulong;
    fn __errno_location() -> *mut libc::c_int;
    fn sprintf(_: *mut libc::c_char, _: *const libc::c_char, _: ...) -> libc::c_int;
    fn stat(__file: *const libc::c_char, __buf: *mut stat) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
pub type __mode_t = libc::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_mode: __mode_t,
    pub st_nlink: __nlink_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub st_rdev: __dev_t,
    pub __pad1: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub __pad2: libc::c_int,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [libc::c_int; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type __syscall_slong_t = libc::c_long;
pub type __time_t = libc::c_long;
pub type __blkcnt_t = libc::c_long;
pub type __blksize_t = libc::c_int;
pub type __off_t = libc::c_long;
pub type __dev_t = libc::c_ulong;
pub type __gid_t = libc::c_uint;
pub type __uid_t = libc::c_uint;
pub type __nlink_t = libc::c_uint;
pub type __ino_t = libc::c_ulong;
unsafe extern "C" fn direxists(mut dir: *const libc::c_char) -> bool {
    let mut buf: stat = stat {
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
    return stat(dir, &mut buf) == 0 as libc::c_int
        && buf.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o40000 as libc::c_int as libc::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn path_search(
    mut tmpl: *mut libc::c_char,
    mut tmpl_len: size_t,
    mut dir: *const libc::c_char,
    mut pfx: *const libc::c_char,
    mut try_tmpdir: bool,
) -> libc::c_int {
    let mut d: *const libc::c_char = std::ptr::null();
    let mut dlen: size_t = 0;
    let mut plen: size_t = 0;
    let mut add_slash: bool = false;

    let default_pfx = b"file\0".as_ptr() as *const libc::c_char;

    if pfx.is_null() || *pfx.offset(0) == 0 {
        pfx = default_pfx;
        plen = 4;
    } else {
        plen = strlen(pfx);
        if plen > 5 {
            plen = 5;
        }
    }

    if try_tmpdir {
        d = secure_getenv(b"TMPDIR\0".as_ptr() as *const libc::c_char);
        if !d.is_null() && direxists(d) != 0 {
            dir = d;
        } else if !(!dir.is_null() && direxists(dir) != 0) {
            dir = std::ptr::null();
        }
    }

    if dir.is_null() {
        if direxists(b"/tmp\0".as_ptr() as *const libc::c_char) != 0 {
            dir = b"/tmp\0".as_ptr() as *const libc::c_char;
        } else if strcmp(
            b"/tmp\0".as_ptr() as *const libc::c_char,
            b"/tmp\0".as_ptr() as *const libc::c_char,
        ) != 0
            && direxists(b"/tmp\0".as_ptr() as *const libc::c_char) != 0
        {
            dir = b"/tmp\0".as_ptr() as *const libc::c_char;
        } else {
            *__errno_location() = 2;
            return -1;
        }
    }

    dlen = strlen(dir);
    add_slash = dlen != 0
        && *dir.offset(dlen.wrapping_sub(1) as isize) as libc::c_int != '/' as i32;

    if tmpl_len
        < dlen
            .wrapping_add(add_slash as libc::c_ulong)
            .wrapping_add(plen)
            .wrapping_add(6)
            .wrapping_add(1)
    {
        *__errno_location() = 22;
        return -1;
    }

    memcpy(tmpl as *mut libc::c_void, dir as *const libc::c_void, dlen);

    let format_string = if !add_slash {
        b"/%.*sXXXXXX\0".as_ptr()
    } else {
        b"/%s%.*sXXXXXX\0".as_ptr()
    };

    if !add_slash {
        sprintf(
            tmpl.offset(dlen as isize),
            format_string as *const libc::c_char,
            plen as libc::c_int,
            pfx,
        );
    } else {
        let slash = b"/\0".as_ptr();
        memcpy(tmpl.offset(dlen as isize) as *mut libc::c_void, slash as *const libc::c_void, 1);
        sprintf(
            tmpl.offset(dlen.wrapping_add(1) as isize),
            b"%.*sXXXXXX\0".as_ptr() as *const libc::c_char,
            plen as libc::c_int,
            pfx,
        );
    }

    0
}
