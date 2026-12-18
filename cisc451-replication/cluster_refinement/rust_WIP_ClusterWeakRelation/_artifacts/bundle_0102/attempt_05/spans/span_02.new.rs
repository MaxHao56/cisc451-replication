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
        widen = false;
        current_block_37 = 9769017674192345533;
    } else {
        let mut i_0: idx_t = suffix_length;
        loop {
            i_0 -= 1;
            if !(i_0 != 0) {
                current_block_37 = 14434620278749266018;
                break;
            }
            *sufindex.offset(i_0 as isize) += 1;
            if suffix_auto != 0 && i_0 == 0 {
                let alphabet_offset = *sufindex.offset(0 as isize) + 1;
                if *suffix_alphabet.offset(alphabet_offset as isize) == 0 {
                    current_block_37 = 9769017674192345533;
                    break;
                }
            }
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
            if *outfile_mid.offset(i_0 as isize) != 0 {
                return;
            }
            *sufindex.offset(i_0 as isize) = 0;
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
        }
        match current_block_37 {
            9769017674192345533 => {}
            _ => {
                error(
                    1,
                    0,
                    gettext(
                        b"output file suffixes exhausted\0" as *const u8
                            as *const libc::c_char,
                    ),
                );
                current_block_37 = 2873832966593178012;
            }
        }
    }
    match current_block_37 {
        9769017674192345533 => {
            widen = outfile_length != 0;
            if !widen {
                outbase_length = strlen(outbase) as idx_t;
                addsuf_length = if !additional_suffix.is_null() {
                    strlen(additional_suffix) as idx_t
                } else {
                    0
                };
                (outfile_length, overflow) = outbase_length.overflowing_add(addsuf_length);
                (outfile_length, overflow) = outfile_length.overflowing_add(suffix_length);
            } else {
                (outfile_length, overflow) = outfile_length.overflowing_add(2);
                suffix_length += 1;
            }
            let mut outfile_size: idx_t = 0;
            (outfile_size, overflow) = outfile_length.overflowing_add(1);
            if overflow {
                xalloc_die();
            }
            outfile = xirealloc(outfile as *mut libc::c_void, outfile_size)
                as *mut libc::c_char;
            if !widen {
                memcpy(
                    outfile as *mut libc::c_void,
                    outbase as *const libc::c_void,
                    outbase_length as libc::c_ulong,
                );
            } else {
                *outfile
                    .offset(
                        outbase_length as isize,
                    ) = *suffix_alphabet
                    .offset(*sufindex.offset(0 as isize) as isize);
                outbase_length += 1;
            }
            outfile_mid = outfile.offset(outbase_length as isize);
            memset(
                outfile_mid as *mut libc::c_void,
                *suffix_alphabet.offset(0 as isize) as libc::c_int,
                suffix_length as libc::c_ulong,
            );
            if !additional_suffix.is_null() {
                memcpy(
                    outfile_mid.offset(suffix_length as isize) as *mut libc::c_void,
                    additional_suffix as *const libc::c_void,
                    addsuf_length as libc::c_ulong,
                );
            }
            *outfile.offset(outfile_length as isize) = 0;
            free(sufindex as *mut libc::c_void);
            sufindex = xicalloc(
                suffix_length,
                ::core::mem::size_of::<idx_t>() as libc::c_ulong as idx_t,
            ) as *mut idx_t;
            if !numeric_suffix_start.is_null() {
                if !widen {
                } else {
                    __assert_fail(
                        b"! widen\0" as *const u8 as *const libc::c_char,
                        b"split.c\0" as *const u8 as *const libc::c_char,
                        423 as libc::c_int as libc::c_uint,
                        (*::core::mem::transmute::<
                            &[u8; 26],
                            &[libc::c_char; 26],
                        >(b"void next_file_name(void)\0"))
                            .as_ptr(),
                    );
                }
                let mut i: idx_t = strlen(numeric_suffix_start) as idx_t;
                memcpy(
                    outfile_mid.offset(suffix_length as isize).offset(-(i as isize))
                        as *mut libc::c_void,
                    numeric_suffix_start as *const libc::c_void,
                    i as libc::c_ulong,
                );
                let mut sufindex_end: *mut idx_t = sufindex
                    .offset(suffix_length as isize);
                loop {
                    i -= 1;
                    if !(i != 0) {
                        break;
                    }
                    sufindex_end = sufindex_end.offset(-1);
                    *sufindex_end = (*numeric_suffix_start.offset(i as isize)
                        as libc::c_int - '0' as i32) as idx_t;
                }
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn create(mut name: *const libc::c_char) -> libc::c_int {
    if filter_command.is_null() {
        if verbose {
            fprintf(
                stdout,
                gettext(b"creating file %s\n\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, name),
            );
        }
        let mut oflags: libc::c_int = 0o1 | 0o100 | 0;
        let mut fd: libc::c_int = open_safer(
            name,
            oflags | 0o200,
            0o400 | 0o200 | 0o400 >> 3 | 0o200 >> 3 | 0o400 >> 3 >> 3 | 0o200 >> 3 >> 3,
        );
        if 0 <= fd || *__errno_location() != 17 {
            return fd;
        }
        fd = open_safer(
            name,
            oflags,
            0o400 | 0o200 | 0o400 >> 3 | 0o200 >> 3 | 0o400 >> 3 >> 3 | 0o200 >> 3 >> 3,
        );
        if fd < 0 {
            return fd;
        }
        let mut out_stat_buf: stat = stat {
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
        if fstat(fd, &mut out_stat_buf) != 0 {
            error(
                1,
                *__errno_location(),
                gettext(b"failed to stat %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, name),
            );
        }
        if psame_inode(&mut in_stat_buf, &mut out_stat_buf) {
            error(
                1,
                0,
                gettext(
                    b"%s would overwrite input; aborting\0" as *const u8
                        as *const libc::c_char,
                ),
                quotearg_style(shell_escape_always_quoting_style, name),
            );
        }
 