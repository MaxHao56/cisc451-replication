unsafe extern "C" fn hm_destroy(mut hm: *mut hashmap_t) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < 256 as std::os::raw::c_int as std::os::raw::c_ulong {
        j = 0 as std::os::raw::c_int as size_t;
        while j < (*hm).cell[i as usize].c {
            free((*(*hm).cell[i as usize].e.offset(j as isize)).k as
                     *mut std::os::raw::c_void);
            j = j.wrapping_add(1)
        }
        free((*hm).cell[i as usize].e as *mut std::os::raw::c_void);
        i = i.wrapping_add(1)
    };
}