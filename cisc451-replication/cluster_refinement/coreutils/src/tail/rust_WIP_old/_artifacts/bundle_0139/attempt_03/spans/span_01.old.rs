pub unsafe extern "C" fn fwrite_wait(
    mut buf: *const libc::c_char,
    mut size: ssize_t,
    mut f: *mut FILE,
) -> bool {
    loop {
        let written: size_t = fwrite_unlocked(
            buf as *const libc::c_void,
            1 as libc::c_int as size_t,
            size as size_t,
            f,
        );
        size = (size as libc::c_ulong).wrapping_sub(written) as ssize_t as ssize_t;
        if size >= 0 as libc::c_int as libc::c_long {} else {
            __assert_fail(
                b"size >= 0\0" as *const u8 as *const libc::c_char,
                b"iopoll.c\0" as *const u8 as *const libc::c_char,
                230 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 49],
                    &[libc::c_char; 49],
                >(b"_Bool fwrite_wait(const char *, ssize_t, FILE *)\0"))
                    .as_ptr(),
            );
        }
        'c_7276: {
            if size >= 0 as libc::c_int as libc::c_long {} else {
                __assert_fail(
                    b"size >= 0\0" as *const u8 as *const libc::c_char,
                    b"iopoll.c\0" as *const u8 as *const libc::c_char,
                    230 as libc::c_int as libc::c_uint,
                    (*::core::mem::transmute::<
                        &[u8; 49],
                        &[libc::c_char; 49],
                    >(b"_Bool fwrite_wait(const char *, ssize_t, FILE *)\0"))
                        .as_ptr(),
                );
            }
        };
        if size <= 0 as libc::c_int as libc::c_long {
            return 1 as libc::c_int != 0;
        }
        if !fwait_for_nonblocking_write(f) {
            return 0 as libc::c_int != 0;
        }
        buf = buf.offset(written as isize);
    };
}