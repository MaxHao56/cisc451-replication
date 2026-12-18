pub unsafe extern "C" fn set_quoting_style(
    mut o: *mut quoting_options,
    mut s: quoting_style,
) {
    (*if !o.is_null() { o } else { &mut default_quoting_options }).style = s;
}