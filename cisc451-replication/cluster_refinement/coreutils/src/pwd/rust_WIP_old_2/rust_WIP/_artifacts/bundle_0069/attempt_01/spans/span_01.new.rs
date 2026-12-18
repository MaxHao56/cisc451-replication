pub unsafe extern "C" fn set_quoting_style(
    o: *mut quoting_options,
    s: quoting_style,
) {
    let target = if o.is_null() {
 