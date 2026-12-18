pub fn get_quoting_style(o: Option<&quoting_options>) -> quoting_style {
    let options = match o {
        Some(opt) => opt,
        None => unsafe { &default_quoting_options },
    };
    options.style
}
#[no_mangle]
pub unsafe extern "C" fn set_quoting_style(
 