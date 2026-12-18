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
            let fresh13 = i_0;
            i_0 = i_0 - 1;
            if !(fresh13 != 0 as libc::c_int as libc::c_long) {
                current_block_37 = 14434620278749266018;
                break;
            }
            let ref mut fresh14 = *sufindex.offset(i_0 as isize);
            *fresh14 += 1;
            let _ = *fresh14;
            if suffix_auto as libc::c_int != 0 && i_0 == 0 as libc::c_int as libc::c_long
                && *suffix_alphabet
                    .offset(
                        (*sufindex.offset(0 as libc::c_int as isize)
                            + 1 as libc::c_int as libc::c_long) as isize,
                    ) == 0
            {
                current_block_37 = 9769017674192345533;
                break;
            }
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
            if *outfile_mid.offset(i_0 as isize) != 0 {
                return;
            }
            *sufindex.offset(i_0 as isize) = 0 as libc::c_int as idx_t;
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
        }
        match current_block_37 {
            9769017674192345533 => {}
            _ => {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"output file suffixes exhausted\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    if 1 as libc::c_int != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"output file suffixes exhausted\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"output file suffixes exhausted\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
                current_block_37 = 2873832966593178012;
            }
        }
    }
    match current_block_37 {
        9769017674192345533 => {
            widen = outfile_length != 0;
            if !widen {
                outbase_length = strlen(outbase) as idx_t;
                addsuf_length = (if !additional_suffix.is_null() {
                    strlen(additional_suffix)
                } else {
                    0 as libc::c_int as libc::c_ulong
                }) as idx_t;
                let (fresh6, fresh7) = (outbase_length + addsuf_length)
                    .overflowing_add(suffix_length);
                *(&mut outfile_length as *mut idx_t) = fresh6;
                overflow = fresh7;
            } else {
                let (fresh8, fresh9) = outfile_length.overflowing_add((2 as libc::c_int).into());
                *(&mut outfile_length as *mut idx_t) = fresh8;
                overflow = fresh9;
                suffix_length += 1;
                suffix_length;
            }
            let mut outfile_size: idx_t = 0;
            let (fresh10, fresh11) = outfile_length.overflowing_add((1 as libc::c_int).into());
            *(&mut outfile_size as *mut idx_t) = fresh10;
            overflow = (overflow as libc::c_int | fresh11 as libc::c_int) != 0;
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
                    .offset(*sufindex.offset(0 as libc::c_int as isize) as isize);
                outbase_length += 1;
                outbase_length;
            }
            outfile_mid = outfile.offset(outbase_length as isize);
            memset(
                outfile_mid as *mut libc::c_void,
                *suffix_alphabet.offset(0 as libc::c_int as isize) as libc::c_int,
                suffix_length as libc::c_ulong,
            );
            if !additional_suffix.is_null() {
                memcpy(
                    outfile_mid.offset(suffix_length as isize) as *mut libc::c_void,
                    additional_suffix as *const libc::c_void,
                    addsuf_length as libc::c_ulong,
                );
            }
            *outfile.offset(outfile_length as isize) = 0 as libc::c_int as libc::c_char;
            free(sufindex as *mut libc::c_void);
            sufindex = xicalloc(
                suffix_length,
                ::core::mem::size_of::<idx_t>() as libc::c_ulong as idx_t,
            ) as *mut idx_t;
            if !numeric_suffix_start.is_null() {
                if !widen {} else {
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
                'c_9037: {
                    if !widen {} else {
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
                };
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
                    let fresh12 = i;
                    i = i - 1;
                    if !(fresh12 != 0 as libc::c_int as libc::c_long) {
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