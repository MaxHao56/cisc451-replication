unsafe extern "C" fn input_file_size(
    mut fd: libc::c_int,
    mut st: *const stat,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) -> off_t {
    let mut size: off_t = 0;
    loop {
        let n_read: ssize_t = read(
            fd,
            buf.offset(size as isize) as *mut libc::c_void,
            (bufsize - size) as size_t,
        );
        if n_read <= 0 {
            return if n_read < 0 { n_read } else { size };
        }
        size += n_read;
        if !(size < bufsize) {
            break;
        }
    }

    let mut cur: off_t = 0;
    let mut end: off_t = 0;
    if usable_st_size(st) != 0 && (*st).st_size < size
        || {
            cur = lseek(fd, 0, 1);
            cur < 0
        } || cur < size
        || {
            end = lseek(fd, 0, 2);
            end < 0
        }
    {
        let mut tmpbuf: *mut libc::c_char = xmalloc(bufsize as size_t) as *mut libc::c_char;
        end = copy_to_tmpfile(fd, tmpbuf, bufsize);
        free(tmpbuf as *mut libc::c_void);
        if end < 0 {
            return end;
        }
        cur = 0;
    }

    if end == off_t::MAX || cur < end {
        if let Some(sum) = size.checked_add(end - cur) {
            size = sum;
        } else {
            *__errno_location() = 75;
            return -1;
        }
    }

    if cur < end {
        let r: off_t = lseek(fd, cur, 0);
        if r < 0 {
            return r;
        }
    }
    return size;
}
unsafe extern "C" fn next_file_name() {
    static mut sufindex: *mut idx_t = 0 as *const idx_t as *mut idx_t;
    static mut outbase_length: idx_t = 0;
    static mut outfile_length: idx_t = 0;
    static mut addsuf_length: idx_t = 0;
    let mut overflow: bool = false;
    let mut widen: bool = false;
    let mut current_block_37: u64;
    if outfile.is_null() {
        overflow = false;
 