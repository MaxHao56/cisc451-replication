pub fn mbszero(ps: *mut mbstate_t) {
    unsafe {
        memset(
            ps as *mut libc::c_void,
            0,
            core::mem::size_of::<mbstate_t>() as libc::c_ulong,
 