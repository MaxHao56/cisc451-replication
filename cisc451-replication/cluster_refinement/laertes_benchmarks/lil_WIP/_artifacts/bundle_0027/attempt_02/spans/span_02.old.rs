pub unsafe extern "C" fn ispunct(mut _c: std::os::raw::c_int) -> std::os::raw::c_int {
    return __istype(_c, 0x2000 as std::os::raw::c_long as std::os::raw::c_ulong);
}