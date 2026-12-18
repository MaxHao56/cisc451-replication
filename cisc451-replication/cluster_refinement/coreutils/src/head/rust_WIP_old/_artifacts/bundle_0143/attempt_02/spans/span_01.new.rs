unsafe extern "C" fn copy_fd(
    src_fd: libc::c_int,
    mut n_bytes: uintmax_t,
) -> Copy_fd_status {
    let mut buf: [libc::c_char; 8192] = [0; 8192];
    let buf_size = buf.len() as size_t;

    while n_bytes > 0 {
        let n_to_read = buf_size.min(n_bytes as size_t);
        let n_read = safe_read(
            src_fd,
            buf.as_mut_ptr() as *mut libc::c_void,
            n_to_read,
        );

        if n_read == usize::MAX.try_into().unwrap() {
            return COPY_FD_READ_ERROR;
        }

        n_bytes -= n_read as uintmax_t;

        if n_read == 0 && n_bytes != 0 {
            return COPY_FD_UNEXPECTED_EOF;
        }

        xwrite_stdout(buf.as_mut_ptr(), n_read);
    }

