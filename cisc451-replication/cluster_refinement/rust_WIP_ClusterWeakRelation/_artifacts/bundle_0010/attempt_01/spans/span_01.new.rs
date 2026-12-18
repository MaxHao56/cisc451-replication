pub unsafe extern "C" fn c_isupper(mut c: libc::c_int) -> bool {
    match c {
        65..=90 => true,
        _ => false,
    }
}
#