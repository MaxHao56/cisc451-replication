use std::io;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::fs::File;

use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn fstat(__fd: libc::c_int, __buf: *mut stat) -> libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
    fn pipe(__pipedes: *mut libc::c_int) -> libc::c_int;
}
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
pub type nlink_t = __nlink_t;
#[no_mangle]
pub fn isapipe(fd: i32) -> i32 {
    match std::fs::File::open(format!("/proc/self/fd/{}", fd)) {
        Ok(file) => {
            match file.metadata() {
                Ok(metadata) => {
                    let mut pipe_link_count_max: u64 = 1;
                    let mut check_for_fifo: bool = true;

                    if !(metadata.file_type().is_socket() || metadata.file_type().is_fifo()) {
                        match std::os::unix::net::UnixStream::pair() {
                            Ok((stream1, _stream2)) => {
                                // Convert UnixStream to File to get metadata
                                let file1 = unsafe { File::from_raw_fd(stream1.as_raw_fd()) };
                                match file1.metadata() {
                                    Ok(pipe_metadata) => {
                                        check_for_fifo = !pipe_metadata.file_type().is_socket();
                                        pipe_link_count_max = pipe_metadata.nlink();
                                    }
                                    Err(_) => {
                                        return -1; // Or some other error code
                                    }
                                }
                            }
                            Err(_) => {
                                return -1; // Or some other error code
                            }
                        }
                    }

                    (metadata.nlink() <= pipe_link_count_max
                        && (if check_for_fifo {
                            metadata.file_type().is_socket()
                        } else {
                            metadata.file_type().is_fifo()
                        })) as i32
                }
                Err(_) => -1, // Or some other error code
            }
        }
        Err(_) => -1, // Or some other error code
    }
}

