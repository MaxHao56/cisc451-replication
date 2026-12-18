use ::libc;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn __assert_fail(
        __assertion: *const libc::c_char,
        __file: *const libc::c_char,
        __line: libc::c_uint,
        __function: *const libc::c_char,
    ) -> !;
    fn poll(__fds: *mut pollfd, __nfds: nfds_t, __timeout: libc::c_int) -> libc::c_int;
    fn fstat(__fd: libc::c_int, __buf: *mut stat) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn fflush_unlocked(__stream: *mut FILE) -> libc::c_int;
    fn fwrite_unlocked(
        __ptr: *const libc::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> size_t;
    fn clearerr_unlocked(__stream: *mut FILE);
    fn fileno(__stream: *mut FILE) -> libc::c_int;
    fn rpl_fclose(stream: *mut FILE) -> libc::c_int;
    fn isapipe(fd: libc::c_int) -> libc::c_int;
}
pub type __dev_t = libc::c_ulong;
pub type __uid_t = libc::c_uint;
pub type __gid_t = libc::c_uint;
pub type __ino_t = libc::c_ulong;
pub type __mode_t = libc::c_uint;
pub type __nlink_t = libc::c_uint;
pub type __off_t = libc::c_long;
pub type __off64_t = libc::c_long;
pub type __time_t = libc::c_long;
pub type __blksize_t = libc::c_int;
pub type __blkcnt_t = libc::c_long;
pub type __ssize_t = libc::c_long;
pub type __syscall_slong_t = libc::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type nfds_t = libc::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: libc::c_int,
    pub events: libc::c_short,
    pub revents: libc::c_short,
}
pub type ssize_t = __ssize_t;
pub type size_t = libc::c_ulong;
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
pub struct _IO_FILE {
    pub _flags: libc::c_int,
    pub _IO_read_ptr: *mut libc::c_char,
    pub _IO_read_end: *mut libc::c_char,
    pub _IO_read_base: *mut libc::c_char,
    pub _IO_write_base: *mut libc::c_char,
    pub _IO_write_ptr: *mut libc::c_char,
    pub _IO_write_end: *mut libc::c_char,
    pub _IO_buf_base: *mut libc::c_char,
    pub _IO_buf_end: *mut libc::c_char,
    pub _IO_save_base: *mut libc::c_char,
    pub _IO_backup_base: *mut libc::c_char,
    pub _IO_save_end: *mut libc::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: libc::c_int,
    pub _flags2: libc::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: libc::c_ushort,
    pub _vtable_offset: libc::c_schar,
    pub _shortbuf: [libc::c_char; 1],
    pub _lock: *mut libc::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut libc::c_void,
    pub __pad5: size_t,
    pub _mode: libc::c_int,
    pub _unused2: [libc::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
unsafe fn iopoll_internal(
    fdin: i32,
    fdout: i32,
    block: bool,
    broken_output: bool,
) -> i32 {
    assert!(fdin != -1 || fdout != -1);

    let mut pfds: [pollfd; 2] = [
        pollfd {
            fd: fdin,
            events: (0x1 | 0x80) as i16,
            revents: 0,
        },
        pollfd {
            fd: fdout,
            events: 0x80 as i16,
            revents: 0,
        },
    ];
    let mut check_out_events: i32 = 0x8 | 0x10 | 0x20;
    let mut ret: i32 = 0;
    if !broken_output {
        pfds[1].events = 0x4 as i16;
        pfds[0].events = pfds[1].events;
        check_out_events = 0x4;
    }
    while ret <= 0 || *__errno_location() == 4 {
        ret = poll(pfds.as_mut_ptr(), 2, if block { -1 } else { 0 });
        if ret < 0 {
            continue;
        }
        if ret == 0 && !block {
            return 0;
        }
        assert!(0 < ret);

        if pfds[0].revents != 0 {
            return 0;
        }
        if pfds[1].revents as i32 & check_out_events != 0 {
            return if broken_output { -2 } else { 0 };
        }
    }
    return -3;
}
#[no_mangle]
pub unsafe fn iopoll(
    fdin: i32,
    fdout: i32,
    block: bool,
) -> i32 {
    iopoll_internal(fdin, fdout, block, true)
}
#[no_mangle]
pub fn iopoll_input_ok(fdin: libc::c_int) -> bool {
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

    let always_ready: bool = unsafe { fstat(fdin, &mut st) == 0 }
        && (st.st_mode & 0o170000 == 0o100000
            || st.st_mode & 0o170000 == 0o60000);

    !always_ready
}
#[no_mangle]
pub fn iopoll_output_ok(fdout: libc::c_int) -> bool {
    unsafe { isapipe(fdout) > 0 }
}
fn fwait_for_nonblocking_write(f: *mut FILE) -> bool {
    if unsafe { !(*__errno_location() == 11 || *__errno_location() == 11) } {
        return false;
    }

    let fd: libc::c_int = unsafe { fileno(f) };
    if fd != -(1 as libc::c_int) {
        if unsafe { iopoll_internal(-(1 as libc::c_int), fd, true, false) != 0 } {
            unsafe { clearerr_unlocked(f) };
            return true;
        }
    }
    unsafe { *__errno_location() = 11 };
    false
}
#[no_mangle]
pub fn fclose_wait(f: *mut FILE) -> bool {
    while unsafe { fflush_unlocked(f) != 0 } {
        if !fwait_for_nonblocking_write(f) {
            break;
        }
    }
    unsafe { rpl_fclose(f) == 0 }
}
#[no_mangle]
pub fn fwrite_wait(mut buf: *const libc::c_char, mut size: isize, mut f: *mut FILE) -> bool {
    loop {
        let written = unsafe { fwrite_unlocked(buf as *const libc::c_void, 1, size as size_t, f) };
        size = size.wrapping_sub(written as isize);
        if size <= 0 {
            return true;
        }
        if !fwait_for_nonblocking_write(f) {
            return false;
        }
        buf = unsafe { buf.offset(written as isize) };
    }
}
