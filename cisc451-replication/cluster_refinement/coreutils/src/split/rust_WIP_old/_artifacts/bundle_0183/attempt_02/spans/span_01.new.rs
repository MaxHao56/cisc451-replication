unsafe extern "C" fn io_blksize(mut st: *const stat) -> idx_t {
    let mut blocksize: idx_t = {
        let blksize = if (*st).st_blksize > 0
            && (*st).st_blksize as libc::c_ulong
                <= (usize::MAX / 8).wrapping_add(1)
        {
            (*st).st_blksize
        } else {
            512
        };
        if blksize <= 0 {
            IO_BUFSIZE as libc::c_int
        } else if (*st).st_blksize > 0
            && (*st).st_blksize as libc::c_ulong
                <= (usize::MAX / 8).wrapping_add(1)
        {
            (*st).st_blksize
        } else {
            512
        }
    } as idx_t;

    blocksize += (IO_BUFSIZE as libc::c_int - 1) as libc::c_long
        - (IO_BUFSIZE as libc::c_int - 1) as libc::c_long % blocksize;

    if (*st).st_mode & 0o170000 as libc::c_uint == 0o100000 as libc::c_uint
        && blocksize & (blocksize - 1) != 0
    {
        let mut leading_zeros: libc::c_int =
            stdc_leading_zeros_ull(blocksize as libc::c_ulonglong) as libc::c_int;
        if (i64::MAX as libc::c_ulonglong)
            < (i64::MAX as libc::c_longlong as libc::c_ulonglong).wrapping_mul(2).wrapping_add(1)
            || leading_zeros != 0
        {
            let mut power: libc::c_ulonglong =
                (1 as libc::c_ulonglong) << 64 as libc::c_int - leading_zeros;
            if power <= i64::MAX as libc::c_ulonglong {
                blocksize = power as idx_t;
            }
        }
    }

    return (if usize::MAX / 2 + 1 < blocksize as libc::c_ulong {
        usize::MAX / 2 + 1
    } else {
        blocksize as libc::c_ulong
    }) as idx_t;
}
#[inline]
unsafe extern "C" fn __gl_setmode(_fd: libc::c_int, _mode: libc::c_int) -> libc::c_int {
    0
}
#[inline]
unsafe extern "C" fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
    __gl_setmode(fd, mode)
}
#[inline]
unsafe extern "C" fn xset_binary_mode_error() {}
#[inline]
unsafe extern "C" fn xset_binary_mode(mut fd: libc::c_int, mut mode: libc::c_int) {
    if set_binary_mode(fd, mode) < 0 as libc::c_int {
        xset_binary_mode_error();
    }
}
static mut filter_command: *const libc::c_char = 0 as *const libc::c_char;
static mut filter_pid: pid_t = 0;
static mut open_pipes: *mut libc::c_int = 0 as *const libc::c_int as *mut libc::c_int;
s