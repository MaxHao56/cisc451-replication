pub unsafe extern "C" fn lil_alloc_list() -> lil_list_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    list =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_list_t>() as std::os::raw::c_ulong) as
            lil_list_t;
    (*list).v = 0 as *mut lil_value_t;
    return list;
}