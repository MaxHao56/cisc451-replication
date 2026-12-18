unsafe extern "C" fn quoting_options_from_style(
    mut style: quoting_style,
) -> quoting_options {
    let mut o: quoting_options = {
        let mut init = quoting_options {
            style: literal_quoting_style,
            flags: 0 as libc::c_int,
            quote_these_too: [0 as libc::c_int as libc::c_uint, 0, 0, 0, 0, 0, 0, 0],
            left_quote: 0 as *const libc::c_char,
            right_quote: 0 as *const libc::c_char,
        };
        init
    };
    if style as libc::c_uint == custom_quoting_style as libc::c_int as libc::c_uint {
        abort();
    }
    o.style = style;
    return o;
}