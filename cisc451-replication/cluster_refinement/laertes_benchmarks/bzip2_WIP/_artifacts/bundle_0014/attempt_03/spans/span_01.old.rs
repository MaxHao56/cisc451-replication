unsafe extern "C" fn bsPutUInt32(mut bs: *mut BitStream, mut c: UInt32) {
    let mut i: Int32 = 0;
    i = 31 as std::os::raw::c_int;
    while i >= 0 as std::os::raw::c_int {
        bsPutBit(bs, (c >> i & 0x1 as std::os::raw::c_int as std::os::raw::c_uint) as Int32);
        i -= 1
    };
}