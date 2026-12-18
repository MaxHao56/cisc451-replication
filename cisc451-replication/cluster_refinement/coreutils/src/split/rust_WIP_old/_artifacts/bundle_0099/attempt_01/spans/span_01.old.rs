pub unsafe extern "C" fn get_quoting_style(
    mut o: *const quoting_options,
) -> quoting_style {
    return (*if !o.is_null() {
        o
    } else {
        &mut default_quoting_options as *mut quoting_options as *const quoting_options
    })
        .style;
}