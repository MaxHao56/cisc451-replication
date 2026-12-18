pub unsafe extern "C" fn quotearg_n_style_colon(
    mut n: libc::c_int,
    mut s: quoting_style,
    mut arg: *const libc::c_char,
) -> *mut libc::c_char {
    let mut options: quoting_options = quoting_options {
        style: literal_quoting_style,
        flags: 0,
        quote_these_too: [0; 8],
        left_quote: 0 as *const libc::c_char,
        right_quote: 0 as *const libc::c_char,
    };
    options = quoting_options_from_style(s);
    set_char_quoting(&mut options, ':' as i32 as libc::c_char, 1 as libc::c_int);
    return quotearg_n_options(
        n,
        arg,
        18446744073709551615 as libc::c_ulong,
        &mut options,
    );
}