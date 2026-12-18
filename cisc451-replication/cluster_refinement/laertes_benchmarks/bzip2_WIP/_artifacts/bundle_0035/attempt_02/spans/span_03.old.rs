unsafe extern "C" fn bsOpenWriteStream(mut stream: *mut FILE)
 -> *mut BitStream {
    let mut bs: *mut BitStream =
        malloc(::std::mem::size_of::<BitStream>() as std::os::raw::c_ulong) as
            *mut BitStream;
    if bs.is_null() {
        mallocFail(::std::mem::size_of::<BitStream>() as std::os::raw::c_ulong as
                       Int32);
    }
    (*bs).handle = stream;
    (*bs).buffer = 0 as std::os::raw::c_int;
    (*bs).buffLive = 0 as std::os::raw::c_int;
    (*bs).mode = 'w' as i32 as Char;
    return bs;
}