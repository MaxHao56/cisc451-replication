pub unsafe extern "C" fn lil_error(mut lil: lil_t,
                                   mut msg: *mut *const std::os::raw::c_char,
                                   mut pos: *mut size_t) -> std::os::raw::c_int {
    if (*lil).error == 0 { return 0 as std::os::raw::c_int }
    *msg = (*lil).err_msg;
    *pos = (*lil).err_head;
    (*lil).error = 0 as std::os::raw::c_int;
    return 1 as std::os::raw::c_int;
}