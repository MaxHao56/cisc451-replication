pub unsafe extern "C" fn lil_alloc_double(mut num: std::os::raw::c_double)
 -> lil_value_t {
    let mut buff: [std::os::raw::c_char; 128] = [0; 128];
    sprintf(buff.as_mut_ptr(), b"%f\x00" as *const u8 as *const std::os::raw::c_char,
            num);
    return alloc_value(buff.as_mut_ptr());
}