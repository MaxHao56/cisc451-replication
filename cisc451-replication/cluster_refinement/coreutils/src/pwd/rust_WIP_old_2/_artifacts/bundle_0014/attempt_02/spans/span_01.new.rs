pub unsafe extern "C" fn get_quoting_style(
    mut o: *const quoting_options,
) -> quoting_style {
    let options: &quoting_options = if o.is_null() {
        &default_quoting_options
    } else {
        &*o
    };
    options.style
}