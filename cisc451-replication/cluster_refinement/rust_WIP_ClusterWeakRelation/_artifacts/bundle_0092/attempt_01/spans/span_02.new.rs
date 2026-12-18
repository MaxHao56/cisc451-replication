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
                n_units_end = n_units_end.wrapping_add(n_start);
            }
        }
        let mut alphabet_len: idx_t = strlen(suffix_alphabet) as idx_t;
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
        if suffix_length < suffix_length_needed as idx_t {
            error(
                1,
                0,
                gettext(
                    b"the suffix length needs to be at least %d\0" as *const u8
                        as *const libc::c_char,
                ),
                suffix_length_needed,
            );
        }
        suffix_auto = false;
        return;
    } else {
        suffix_length = std::cmp::max(2, suffix_length_needed) as idx_t;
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
        fputs_unlocked(
            gettext(
                b"Output pieces of FILE to PREFIXaa, PREFIXab, ...;\ndefault size is 1000 lines, and default PREFIX is 'x'.\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
        emit_stdin_note();
        emit_mandatory_arg_note();
        fprintf(
            stdout,
            gettext(
                b"  -a, --suffix-length=N   generate suffixes of length N (default %d)\n      --additional-suffix=SUFFIX  append an additional SUFFIX to file names\n  -b, --bytes=SIZE        put SIZE bytes per output file\n  -C, --line-bytes=SIZE   put at most SIZE bytes of records per output file\n  -d                      use numeric suffixes starting at 0, not alphabetic\n      --numeric-suffixes[=FROM]  same as -d, but allow setting the start value\n  -x                      use hex suffixes starting at 0, not alphabetic\n      --hex-suffixes[=FROM]  same as -x, but allow setting the start value\n  -e, --elide-empty-files  do not generate empty output files with '-n'\n      --filter=COMMAND    write to shell COMMAND; file name is $FILE\n  -l, --lines=NUMBER      put NUMBER lines/records per output file\n  -n, --number=CHUNKS     generate CHUNKS output files; see explanation below\n  -t, --separator=SEP     use SEP instead of newline as the record separator;\n                            '\\0' (zero) specifies the NUL character\n  -u, --unbuffered        immediately copy input to output with '-n r/...'\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            2 as libc::c_int,
        );
        fputs_unlocked(
            gettext(
                b"      --verbose           print a diagnostic just before each\n                            output file is opened\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"      --help        display this help and exit\n\0" as *const u8
 