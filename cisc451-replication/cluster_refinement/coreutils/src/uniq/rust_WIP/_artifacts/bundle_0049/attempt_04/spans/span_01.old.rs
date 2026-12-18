pub unsafe extern "C" fn initbuffer(mut linebuffer: *mut linebuffer) {
    memset(
        linebuffer as *mut libc::c_void,
        0 as libc::c_int,
        ::core::mem::size_of::<linebuffer>() as libc::c_ulong,
    );
}