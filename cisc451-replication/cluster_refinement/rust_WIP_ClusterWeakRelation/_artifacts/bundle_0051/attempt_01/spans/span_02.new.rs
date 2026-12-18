pub unsafe extern "C" fn c_ispunct(c: libc::c_int) -> bool {
    match c {
        33..=47 | 58..=64 | 91..=96 | 123..=126 => true,
        _ => false,
    }
}
#[no_mangle]
#