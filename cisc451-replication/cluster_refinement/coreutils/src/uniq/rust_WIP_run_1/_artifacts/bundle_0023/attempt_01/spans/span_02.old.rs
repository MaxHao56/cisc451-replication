unsafe extern "C" fn writeline(
    mut line: *const linebuffer,
    mut match_0: bool,
    mut linecount: intmax_t,
) {
    if if linecount == 0 as libc::c_int as libc::c_long {
        output_unique as libc::c_int
    } else if !match_0 {
        output_first_repeated as libc::c_int
    } else {
        output_later_repeated as libc::c_int
    } == 0
    {
        return;
    }
    if count_occurrences {
        printf(
            b"%7jd \0" as *const u8 as *const libc::c_char,
            linecount + 1 as libc::c_int as libc::c_long,
        );
    }
    if fwrite_unlocked(
        (*line).buffer as *const libc::c_void,
        ::core::mem::size_of::<libc::c_char>() as libc::c_ulong,
        (*line).length as size_t,
        stdout,
    ) != (*line).length as libc::c_ulong
    {
        write_error();
    }
}