pub unsafe extern "C" fn lil_arg(mut argv: *mut lil_value_t,
                                 mut index: size_t) -> lil_value_t {
    return if !argv.is_null() {
               *argv.offset(index as isize)
           } else { 0 as lil_value_t };
}