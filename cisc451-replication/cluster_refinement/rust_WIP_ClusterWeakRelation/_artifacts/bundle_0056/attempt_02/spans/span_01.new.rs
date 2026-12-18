pub fn get_quoting_style(o: Option<&quoting_options>) -> quoting_style {
    let options = unsafe { o.unwrap_or(&default_quoting_options) };
    options.style
}
#[no_mangle]
pub unsafe extern "C" fn set_quoting_style(
    mut o: *mut quoting_options,
    mut s: quoting_style,
) {
 