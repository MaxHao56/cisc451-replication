unsafe extern "C" fn bsPutBit(mut bs: *mut BitStream, mut bit: Int32) {
    if (*bs).buffLive == 8 as std::os::raw::c_int {
        let mut retVal: Int32 =
            putc((*bs).buffer as UChar as std::os::raw::c_int, (*bs).handle);
        if retVal == -(1 as std::os::raw::c_int) { writeError(); }
        bytesOut = bytesOut.wrapping_add(1);
        (*bs).buffLive = 1 as std::os::raw::c_int;
        (*bs).buffer = bit & 0x1 as std::os::raw::c_int
    } else {
        (*bs).buffer =
            (*bs).buffer << 1 as std::os::raw::c_int | bit & 0x1 as std::os::raw::c_int;
        (*bs).buffLive += 1
    };
}