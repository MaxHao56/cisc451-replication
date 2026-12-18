pub fn quotearg_buffer(
    buffer: *mut libc::c_char,
    buffersize: size_t,
    arg: *const libc::c_char,
    argsize: size_t,
    o: *const quoting_options,
) -> size_t {
    let p: *const quoting_options = if !o.is_null() {
        o
    } else {
        unsafe { &default_quoting_options }
    };
    let e: libc::c_int = unsafe { *__errno_location() };
    let r: size_t = unsafe {
        quotearg_buffer_restyled(
            buffer,
            buffersize,
            arg,
            argsize,
            (*p).style,
            (*p).flags,
            ((*p).quote_these_too).as_ptr(),
            (*p).left_quote,
            (*p).right_quote,
        )
    };
 