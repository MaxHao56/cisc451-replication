pub fn set_quoting_flags(o: Option<&mut quoting_options>, i: libc::c_int) -> libc::c_int {
    let mut o = o.map_or(&mut default_quoting_options, |x| x);
    let r = o.flags;
    o.flags = i;
    r
}
#[no_mangle]
pub unsafe extern "C" fn set_custom_quoting(
    mut o: *mut quoting_options,
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
)