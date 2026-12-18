unsafe extern "C" fn ee_skip_spaces(mut ee: *mut expreval_t) {
    while (*ee).head < (*ee).len &&
              isspace(*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int)
                  != 0 {
        (*ee).head = (*ee).head.wrapping_add(1)
    };
}