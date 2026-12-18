unsafe extern "C" fn quoting_options_from_style(
    mut style: quoting_style,
) -> quoting_options {
    let mut o: quoting_options = quoting_options {
        style: literal_quoting_style,
        flags: 0,
        quote_these_too: [0; 8],
        left_quote: std::ptr::null(),
        right_quote: std::ptr::null(),
    };

    if style as libc::c_uint == custom_quoting_style as libc::c_int as libc::c_uint {
        abort();
    }

    o.style = style;
    o
}
u