pub fn get_quoting_style(o: Option<&quoting_options>) -> quoting_style {
    let o = o.unwrap_or(unsafe { &default_quoting_options });
    o.style
}
#[no_mangle]
pub unsafe extern "C" fn set_quoting_style(
    o: *mut quoting_options,
    s: quoting_style,
) {
 