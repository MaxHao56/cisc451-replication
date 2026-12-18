unsafe extern "C" fn fnc_embed_write(mut lil: lil_t,
                                     mut msg: *const std::os::raw::c_char) {
    let mut len: size_t =
        strlen(msg).wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong);
    (*lil).embed =
        realloc((*lil).embed as *mut std::os::raw::c_void,
                (*lil).embedlen.wrapping_add(len)) as *mut std::os::raw::c_char;
    memcpy((*lil).embed.offset((*lil).embedlen as isize) as *mut std::os::raw::c_void,
           msg as *const std::os::raw::c_void, len);
    (*lil).embedlen =
        ((*lil).embedlen as
             std::os::raw::c_ulong).wrapping_add(len.wrapping_sub(1 as std::os::raw::c_int as
                                                              std::os::raw::c_ulong))
            as size_t as size_t;
}