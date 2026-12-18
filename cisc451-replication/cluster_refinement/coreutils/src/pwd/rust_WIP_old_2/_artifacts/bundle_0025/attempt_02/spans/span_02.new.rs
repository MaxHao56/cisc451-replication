pub unsafe extern "C" fn mbszero(ps: *mut mbstate_t) {
    memset(
        ps as *mut libc::c_void,
        0,
        (::core::mem::size_of::<mbstate_t>() as libc::size_t).try_into().unwrap(),
    );
}