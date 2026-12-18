unsafe extern "C" fn hm_get(mut hm: *mut hashmap_t,
                            mut key: *const std::os::raw::c_char)
 -> *mut std::os::raw::c_void {
    let mut cell: *mut hashcell_t =
        (*hm).cell.as_mut_ptr().offset((hm_hash(key) &
                                            0xff as std::os::raw::c_int as
                                                std::os::raw::c_ulong) as isize);
    let mut i: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*cell).c {
        if strcmp(key, (*(*cell).e.offset(i as isize)).k) == 0 {
            return (*(*cell).e.offset(i as isize)).v
        }
        i = i.wrapping_add(1)
    }
    return 0 as *mut std::os::raw::c_void;
}