unsafe extern "C" fn set_suffix_length(
    mut n_units: intmax_t,
    mut split_type: Split_type,
) {
    let mut suffix_length_needed: libc::c_int = 0;
    if !numeric_suffix_start.is_null() {
        suffix_auto = false;
    }
    if split_type as libc::c_uint == type_chunk_bytes as libc::c_int as libc::c_uint
        || split_type as libc::c_uint == type_chunk_lines as libc::c_int as libc::c_uint
        || split_type as libc::c_uint == type_rr as libc::c_int as libc::c_uint
    {
        let mut n_units_end: intmax_t = n_units - 1;
        if !numeric_suffix_start.is_null() {
            let mut n_start: intmax_t = 0;
            let mut e: strtol_error = xstrtoimax(
                numeric_suffix_start,
                0 as *mut *mut libc::c_char,
                10,
                &mut n_start,
                b"\0" as *const u8 as *const libc::c_char,
            );
            if e as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint
                && n_start < n_units
            {
                let (new_n_units_end, overflow) = n_units_end.overflowing_add(n_start);
                n_units_end = new_n_units_end;
                if overflow {
                    n_units_end = i64::MAX;
                }
            }
        }
        let alphabet_len: idx_t = strlen(suffix_alphabet) as idx_t;
        loop {
            suffix_length_needed += 1;
            n_units_end /= alphabet_len;
            if n_units_end == 0 {
                break;
            }
        }
        suffix_auto = false;
    }
    if suffix_length != 0 {
        if suffix_length < suffix_length_needed as libc::c_long {
            if false {
                error(
                    1,
                    0,
                    gettext(
                        b"the suffix length needs to be at least %d\0" as *const u8
                            as *const libc::c_char,
                    ),
                    suffix_length_needed,
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    0,
                    gettext(
                        b"the suffix length needs to be at least %d\0" as *const u8
                            as *const libc::c_char,
                    ),
                    suffix_length_needed,
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
        suffix_auto = false;
        return;
    } else {
        suffix_length = (if 2 > suffix_length_needed {
            2
        } else {
            suffix_length_needed
        }) as idx_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn usage(mut status: libc::c_int) {
    if status != 0 as libc::c_int {
        fprintf(
            stderr,
            gettext(
                b"Try '%s --help' for more information.\n\0" as *const u8
                    as *const libc::c_char,
            ),
            program_name,
        );
    } else {
        printf(
            gettext(
                b"Usage: %s [OPTION]... [FILE [PREFIX]]\n\0" as *const u8
                    as *const libc::c_char,
            ),
            program_name,
        );
 