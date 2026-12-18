pub unsafe extern "C" fn quotearg_buffer(
    mut buffer: *mut libc::c_char,
    mut buffersize: size_t,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
    mut o: *const quoting_options,
) -> size_t {
    let mut p: *const quoting_options = if !o.is_null() {
        o
    } else {
        &mut default_quoting_options as *mut quoting_options as *const quoting_options
    };
    let mut e: libc::c_int = *__errno_location();
    let mut r: size_t = quotearg_buffer_restyled(
        buffer,
        buffersize,
        arg,
        argsize,
        (*p).style,
        (*p).flags,
        ((*p).quote_these_too).as_ptr(),
        (*p).left_quote,
        (*p).right_quote,
    );
    *__errno_location() = e;
    return r;
}