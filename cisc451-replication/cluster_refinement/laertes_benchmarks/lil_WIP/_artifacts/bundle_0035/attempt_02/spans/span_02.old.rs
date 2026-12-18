unsafe extern "C" fn hm_init(mut hm: *mut hashmap_t) {
    memset(hm as *mut std::os::raw::c_void, 0 as std::os::raw::c_int,
           ::std::mem::size_of::<hashmap_t>() as std::os::raw::c_ulong);
}