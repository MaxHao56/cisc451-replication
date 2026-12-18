unsafe extern "C" fn set_suffix_length(
    mut n_units: intmax_t,
    mut split_type: Split_type,
) {
    let mut suffix_length_needed: libc::c_int = 0 as libc::c_int;
    if !numeric_suffix_start.is_null() {
        suffix_auto = 0 as libc::c_int != 0;
    }
    if split_type as libc::c_uint == type_chunk_bytes as libc::c_int as libc::c_uint
        || split_type as libc::c_uint == type_chunk_lines as libc::c_int as libc::c_uint
        || split_type as libc::c_uint == type_rr as libc::c_int as libc::c_uint
    {
        let mut n_units_end: intmax_t = n_units - 1 as libc::c_int as libc::c_long;
        if !numeric_suffix_start.is_null() {
            let mut n_start: intmax_t = 0;
            let mut e: strtol_error = xstrtoimax(
                numeric_suffix_start,
                0 as *mut *mut libc::c_char,
                10 as libc::c_int,
                &mut n_start,
                b"\0" as *const u8 as *const libc::c_char,
            );
            if e as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint
                && n_start < n_units
            {
                let (fresh0, fresh1) = n_units_end.overflowing_add(n_start);
                *(&mut n_units_end as *mut intmax_t) = fresh0;
                if fresh1 {
                    n_units_end = 9223372036854775807 as libc::c_long;
                }
            }
        }
        let mut alphabet_len: idx_t = strlen(suffix_alphabet) as idx_t;
        loop {
            suffix_length_needed += 1;
            suffix_length_needed;
            n_units_end /= alphabet_len;
            if !(n_units_end != 0) {
                break;
            }
        }
        suffix_auto = 0 as libc::c_int != 0;
    }
    if suffix_length != 0 {
        if suffix_length < suffix_length_needed as libc::c_long {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"the suffix length needs to be at least %d\0" as *const u8
                            as *const libc::c_char,
                    ),
                    suffix_length_needed,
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
                            b"the suffix length needs to be at least %d\0" as *const u8
                                as *const libc::c_char,
                        ),
                        suffix_length_needed,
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
                            b"the suffix length needs to be at least %d\0" as *const u8
                                as *const libc::c_char,
                        ),
                        suffix_length_needed,
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        suffix_auto = 0 as libc::c_int != 0;
        return;
    } else {
        suffix_length = (if 2 as libc::c_int > suffix_length_needed {
            2 as libc::c_int
        } else {
            suffix_length_needed
        }) as idx_t;
    };
}