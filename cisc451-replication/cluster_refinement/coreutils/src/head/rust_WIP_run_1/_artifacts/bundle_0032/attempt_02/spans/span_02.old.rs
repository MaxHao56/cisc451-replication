unsafe extern "C" fn copy_fd(
    mut src_fd: libc::c_int,
    mut n_bytes: uintmax_t,
) -> Copy_fd_status {
    let mut buf: [libc::c_char; 8192] = [0; 8192];
    let buf_size: size_t = ::core::mem::size_of::<[libc::c_char; 8192]>()
        as libc::c_ulong;
    while (0 as libc::c_int as libc::c_ulong) < n_bytes {
        let mut n_to_read: size_t = if buf_size < n_bytes { buf_size } else { n_bytes };
        let mut n_read: size_t = safe_read(
            src_fd,
            buf.as_mut_ptr() as *mut libc::c_void,
            n_to_read,
        );
        if n_read == -(1 as libc::c_int) as size_t {
            return COPY_FD_READ_ERROR;
        }
        n_bytes = (n_bytes as libc::c_ulong).wrapping_sub(n_read) as uintmax_t
            as uintmax_t;
        if n_read == 0 as libc::c_int as libc::c_ulong
            && n_bytes != 0 as libc::c_int as libc::c_ulong
        {
            return COPY_FD_UNEXPECTED_EOF;
        }
        xwrite_stdout(buf.as_mut_ptr(), n_read);
    }
    return COPY_FD_OK;
}