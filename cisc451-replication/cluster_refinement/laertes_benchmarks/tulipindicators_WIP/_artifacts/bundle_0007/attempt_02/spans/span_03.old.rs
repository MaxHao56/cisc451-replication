pub extern "C" fn ti_version() -> *const std::os::raw::c_char {
    return b"0.8.4\x00" as *const u8 as *const std::os::raw::c_char;
}