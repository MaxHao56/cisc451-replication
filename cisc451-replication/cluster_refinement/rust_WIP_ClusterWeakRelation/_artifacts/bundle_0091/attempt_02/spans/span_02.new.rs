unsafe extern "C" fn io_blksize(mut st: *const stat) -> idx_t {
    let mut blocksize: idx_t = (if ((*st).st_blksize > 0
        && (*st).st_blksize as libc::c_ulong <= size_t::MAX / 8 + 1)
    {
        (*st).st_blksize
    } else {
        512
    }) as idx_t;
    blocksize = (blocksize as i64 + (IO_BUFSIZE as i64 - 1) - (IO_BUFSIZE as i64 - 1) % blocksize as i64) as idx_t;
    if (*st).st_mode & 0o170000 == 0o100000
        && blocksize & blocksize - 1 != 0
    {
        let mut leading_zeros: libc::c_int = stdc_leading_zeros_ull(
            blocksize as libc::c_ulonglong,
        ) as libc::c_int;
        if u64::MAX < u64::MAX.wrapping_mul(2).wrapping_add(1) || leading_zeros != 0
        {
            let mut power: libc::c_ulonglong = (1 as libc::c_ulonglong)
                << 64 - leading_zeros;
            if power <= i64::MAX as libc::c_ulonglong {
                blocksize = power as idx_t;
            }
        }
    }
    return (if u64::MAX / 2 + 1 < blocksize as libc::c_ulong {
        u64::MAX / 2 + 1
    } else {
        blocksize as libc::c_ulong
    }) as idx_t;
}
#[inline]
unsafe extern "C" fn __gl_setmode(
    mut _fd: libc::c_int,
    mut _mode: libc::c_int,
) -> libc::c_int {
    return 0 as libc::c_int;
}
#[inline]
unsafe extern "C" fn set_binary_mode(
    mut fd: libc::c_int,
    mut mode: libc::c_int,
) -> libc::c_int {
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
static mut open_pipes_alloc: idx_t = 0;
static mut n_open_pipes: libc::c_int = 0;
static mut default_SIGPIPE: bool = false;
static mut outbase: *const libc::c_char = 0 as *const libc::c_char;
static mut outfile: *mut libc::c_char = 0 as *const libc::c_char as *mut libc::c_char;
static mut outfile_mid: *mut libc::c_char = 0 as *const libc::c_char
    as *mut libc::c_char;
static mut suffix_auto: bool = 1 as libc::c_int != 0;
static mut suffix_length: idx_t = 0;
static mut suffix_alphabet: *const libc::c_char = b"abcdefghijklmnopqrstuvwxyz\0"
    as *const u8 as *const libc::c_char;
static mut numeric_suffix_start: *const libc::c_char = 0 as *const libc::c_char;
s