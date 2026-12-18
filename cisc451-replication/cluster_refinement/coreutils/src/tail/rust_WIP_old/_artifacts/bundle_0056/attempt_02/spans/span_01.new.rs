pub fn get_quoting_style(o: Option<&quoting_options>) -> quoting_style {
    let o = o.unwrap_or(unsafe { &default_quoting_options });
    o.style
}
#[no_mangle]
pub unsafe extern "C" fn set_quoting_style(
    mut o: *mut quoting_options,
    mut s: quoting_style,
) {
 