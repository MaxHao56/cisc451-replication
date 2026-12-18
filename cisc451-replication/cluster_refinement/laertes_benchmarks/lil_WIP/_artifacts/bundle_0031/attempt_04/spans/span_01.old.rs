unsafe extern "C" fn hm_hash(mut key: *const std::os::raw::c_char) -> std::os::raw::c_ulong {
    let mut hash: std::os::raw::c_ulong = 5381 as std::os::raw::c_int as std::os::raw::c_ulong;
    let mut c: std::os::raw::c_int = 0;
    loop  {
        let fresh0 = key;
        key = key.offset(1);
        c = *fresh0 as std::os::raw::c_int;
        if !(c != 0) { break ; }
        hash =
            (hash <<
                 5 as
                     std::os::raw::c_int).wrapping_add(hash).wrapping_add(c as
                                                                      std::os::raw::c_ulong)
    }
    return hash;
}