pub unsafe extern "C" fn BZ2_bzWriteClose(mut bzerror: *mut std::os::raw::c_int,
                                          mut b: *mut std::os::raw::c_void,
                                          mut abandon: std::os::raw::c_int,
                                          mut nbytes_in: *mut std::os::raw::c_uint,
                                          mut nbytes_out: *mut std::os::raw::c_uint) {
    BZ2_bzWriteClose64(bzerror, b, abandon, nbytes_in, 0 as *mut std::os::raw::c_uint,
                       nbytes_out, 0 as *mut std::os::raw::c_uint);
}