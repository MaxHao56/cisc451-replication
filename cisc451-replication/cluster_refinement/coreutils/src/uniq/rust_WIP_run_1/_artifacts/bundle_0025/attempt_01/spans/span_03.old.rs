unsafe extern "C" fn swap_lines(
    mut a: *mut *mut linebuffer,
    mut b: *mut *mut linebuffer,
) {
    let mut tmp: *mut linebuffer = *a;
    *a = *b;
    *b = tmp;
}