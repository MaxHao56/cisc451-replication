unsafe extern "C" fn next_file_name() {
    static mut SUFINDEX: *mut idx_t = 0 as *const idx_t as *mut idx_t;
    static mut OUTBASE_LENGTH: idx_t = 0;
    static mut OUTFILE_LENGTH: idx_t = 0;
    static mut ADDSUF_LENGTH: idx_t = 0;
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
            let fresh13 = i_0;
            i_0 -= 1;
            if fresh13 == 0 {
                current_block_37 = 14434620278749266018;
                break;
            }
            let fresh14 = &mut *SUFINDEX.offset(i_0 as isize);
            *fresh14 += 1;
            let _ = *fresh14;
            if suffix_auto as libc::c_int != 0 && i_0 == 0
                && *suffix_alphabet
                    .offset(
                        (*SUFINDEX.offset(0)
                            + 1) as isize,
                    ) == 0
            {
                current_block_37 = 9769017674192345533;
                break;
            }
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*SUFINDEX.offset(i_0 as isize) as isize);
            if *outfile_mid.offset(i_0 as isize) != 0 {
                return;
            }
            *SUFINDEX.offset(i_0 as isize) = 0;
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*SUFINDEX.offset(i_0 as isize) as isize);
        }
        match current_block_37 {
            9769017674192345533 => {}
            _ => {
                if 0 != 0 {
                    error(
                        1,
                        0,
                        gettext(
                            b"output file suffixes exhausted\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    ({
                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            0,
                            gettext(
                                b"output file suffixes exhausted\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                    ({
                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            0,
                            gettext(
                                b"output file suffixes exhausted\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
                current_block_37 = 2873832966593178012;
            }
        }
    }
    match current_block_37 {
        9769017674192345533 => {
            widen = OUTFILE_LENGTH != 0;
            if !widen {
                OUTBASE_LENGTH = strlen(outbase) as idx_t;
                ADDSUF_LENGTH = if !additional_suffix.is_null() {
                    strlen(additional_suffix) as idx_t
                } else {
                    0
                };
                let (fresh6, fresh7) = (OUTBASE_LENGTH + ADDSUF_LENGTH).overflowing_add(suffix_length);
                OUTFILE_LENGTH = fresh6;
                overflow = fresh7;
            } else {
                let (fresh8, fresh9) = OUTFILE_LENGTH.overflowing_add(2);
                OUTFILE_LENGTH = fresh8;
                overflow = fresh9;
                suffix_length += 1;
            }
            let mut outfile_size: idx_t = 0;
            let (fresh10, fresh11) = OUTFILE_LENGTH.overflowing_add(1);
            outfile_size = fresh10;
            overflow = (overflow as i32 | fresh11 as i32) != 0;
            if overflow {
                xalloc_die();
            }
            outfile = xirealloc(outfile as *mut libc::c_void, outfile_size)
                as *mut libc::c_char;
            if !widen {
                memcpy(
                    outfile as *mut libc::c_void,
                    outbase as *const libc::c_void,
                    OUTBASE_LENGTH as libc::c_ulong,
                );
            } else {
                *outfile
                    .offset(
                        OUTBASE_LENGTH as isize,
                    ) = *suffix_alphabet.offset(*SUFINDEX.offset(0) as isize);
                OUTBASE_LENGTH += 1;
            }
            outfile_mid = outfile.offset(OUTBASE_LENGTH as isize);
            memset(
                outfile_mid as *mut libc::c_void,
                *suffix_alphabet.offset(0) as i32,
                suffix_length as libc::c_ulong,
            );
            if !additional_suffix.is_null() {
                memcpy(
                    outfile_mid.offset(suffix_length as isize) as *mut libc::c_void,
                    additional_suffix as *const libc::c_void,
                    ADDSUF_LENGTH as libc::c_ulong,
                );
            }
            *outfile.offset(OUTFILE_LENGTH as isize) = 0;
            free(SUFINDEX as *mut libc::c_void);
            SUFINDEX = xicalloc(
                suffix_length,
                ::core::mem::size_of::<idx_t>() as libc::c_ulong as idx_t,
            ) as *mut idx_t;
            if !numeric_suffix_start.is_null() {
                if !widen {} else {
                    __assert_fail(
                        b"! widen\0" as *const u8 as *const libc::c_char,
                        b"split.c\0" as *const u8 as *const libc::c_char,
                        423,
                        (*::core::mem::transmute::<
                            &[u8; 26],
                            &[libc::c_char; 26],
                        >(b"void next_file_name(void)\0"))
                            .as_ptr(),
                    );
                }
                'c_9037: {
                    if !widen {} else {
                        __assert_fail(
                            b"! widen\0" as *const u8 as *const libc::c_char,
                            b"split.c\0" as *const u8 as *const libc::c_char,
                            423,
                            (*::core::mem::transmute::<
                                &[u8; 26],
                                &[libc::c_char; 26],
                            >(b"void next_file_name(void)\0"))
                                .as_ptr(),
                        );
                    }
                };
                let mut i: idx_t = strlen(numeric_suffix_start) as idx_t;
                memcpy(
                    outfile_mid.offset(suffix_length as isize).offset(-(i as isize))
                        as *mut libc::c_void,
                    numeric_suffix_start as *const libc::c_void,
                    i as libc::c_ulong,
                );
                let mut sufindex_end: *mut idx_t = SUFINDEX
                    .offset(suffix_length as isize);
                loop {
                    let fresh12 = i;
                    i -= 1;
                    if fresh12 == 0 {
                        break;
                    }
                    sufindex_end = sufindex_end.offset(-1);
                    *sufindex_end = (*numeric_suffix_start.offset(i as isize)
                        as i32 - '0' as i32) as idx_t;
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
 