pub unsafe extern "C" fn ti_buffer_new(mut size: std::os::raw::c_int)
 -> *mut ti_buffer {
    let s: std::os::raw::c_int =
        ::std::mem::size_of::<ti_buffer>() as std::os::raw::c_ulong as std::os::raw::c_int +
            (size - 1 as std::os::raw::c_int) *
                ::std::mem::size_of::<std::os::raw::c_double>() as std::os::raw::c_ulong as
                    std::os::raw::c_int;
    let mut ret: *mut ti_buffer =
        malloc(s as std::os::raw::c_uint as std::os::raw::c_ulong) as *mut ti_buffer;
    (*ret).size = size;
    (*ret).pushes = 0 as std::os::raw::c_int;
    (*ret).index = 0 as std::os::raw::c_int;
    (*ret).sum = 0 as std::os::raw::c_int as std::os::raw::c_double;
    return ret;
}