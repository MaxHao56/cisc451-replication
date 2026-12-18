pub unsafe extern "C" fn lil_alloc_integer(mut num: lilint_t) -> lil_value_t {
    let mut buff: [std::os::raw::c_char; 128] = [0; 128];
    sprintf(buff.as_mut_ptr(),
            b"%lli\x00" as *const u8 as *const std::os::raw::c_char, num);
    return alloc_value(buff.as_mut_ptr());
}