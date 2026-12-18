pub unsafe extern "C" fn set_custom_quoting(
    mut o: *mut quoting_options,
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
) {
    if o.is_null() {
        o = &mut default_quoting_options;
    }
    (*o).style = custom_quoting_style;
    if left_quote.is_null() || right_quote.is_null() {
        abort();
    }
    (*o).left_quote = left_quote;
    (*o).right_quote = right_quote;
}