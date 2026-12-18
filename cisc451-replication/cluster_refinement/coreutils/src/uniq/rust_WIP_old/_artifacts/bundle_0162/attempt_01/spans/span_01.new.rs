unsafe extern "C" fn swap_lines(
    a: *mut *mut linebuffer,
    b: *mut *mut linebuffer,
) {
    let tmp = *a;
    *a = *b;
    *b = tmp;
}