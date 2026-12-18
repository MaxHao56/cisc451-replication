pub unsafe extern "C" fn set_char_quoting(
    mut o: *mut quoting_options,
    mut c: libc::c_char,
    mut i: libc::c_int,
) -> libc::c_int {
    let uc: libc::c_uchar = c as libc::c_uchar;
    let o = if o.is_null() {
        &mut default_quoting_options
    } else {
        &mut *o
    };
    let p: *mut libc::c_uint = o
        .quote_these_too
        .as_mut_ptr()
        .offset((uc as libc::c_ulong / (std::mem::size_of::<libc::c_int>() as libc::c_ulong * 8)) as isize);
    let shift: libc::c_int = (uc as libc::c_ulong % (std::mem::size_of::<libc::c_int>() as libc::c_ulong * 8)) as libc::c_int;
    let r: libc::c_int = ((*p >> shift) & 1) as libc::c_int;
    *p ^= (((i & 1) ^ r) << shift) as libc::c_uint;
    r
}
#[no_mangle]
pub unsafe extern "C" fn set_quoting_flags(
    mut o: *mut quoting_options,
    mut i: libc::c_int,
) -> libc::c_int {
    let mut r: libc::c_int = 0;
    let mut o = if o.is_null() {
        &mut default_quoting_options
    } else {
 