pub unsafe extern "C" fn lil_set_error(mut lil: lil_t,
                                       mut msg: *const std::os::raw::c_char) {
    if (*lil).error != 0 { return }
    free((*lil).err_msg as *mut std::os::raw::c_void);
    (*lil).error = 2 as std::os::raw::c_int;
    (*lil).err_head = 0 as std::os::raw::c_int as size_t;
    (*lil).err_msg =
        strclone(if !msg.is_null() {
                     msg
                 } else { b"\x00" as *const u8 as *const std::os::raw::c_char });
}