pub fn set_quoting_flags(o: Option<&mut quoting_options>, i: libc::c_int) -> libc::c_int {
    let mut o = match o {
        Some(x) => x,
        None => unsafe { &mut default_quoting_options },
    };
    let r = o.flags;
    o.flags = i;
    r
}
#[no_mangle]
pub unsafe extern "C" fn set_custom_quoting(
 