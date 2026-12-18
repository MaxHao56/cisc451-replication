pub unsafe extern "C" fn quotearg_char_mem(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
    mut ch: libc::c_char,
) -> *mut libc::c_char {
    let mut options: quoting_options = quoting_options {
        style: literal_quoting_style,
        flags: 0,
        quote_these_too: [0; 8],
        left_quote: std::ptr::null(),
        right_quote: std::ptr::null(),
    };
    options = default_quoting_options;
    set_char_quoting(&mut options, ch, 1 as libc::c_int);
    quotearg_n_options(0 as libc::c_int, arg, argsize, &mut options)
}