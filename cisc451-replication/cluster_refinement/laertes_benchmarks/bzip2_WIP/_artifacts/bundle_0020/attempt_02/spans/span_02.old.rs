pub unsafe extern "C" fn BZ2_bzerror(mut b: *mut std::os::raw::c_void,
                                     mut errnum: *mut std::os::raw::c_int)
 -> *const std::os::raw::c_char {
    let mut err: std::os::raw::c_int = (*(b as *mut bzFile)).lastErr;
    if err > 0 as std::os::raw::c_int { err = 0 as std::os::raw::c_int }
    *errnum = err;
    return bzerrorstrings[(err * -(1 as std::os::raw::c_int)) as usize];
}