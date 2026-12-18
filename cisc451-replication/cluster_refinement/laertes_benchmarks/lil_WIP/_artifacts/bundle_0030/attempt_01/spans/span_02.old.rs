unsafe extern "C" fn hm_put(mut hm: *mut hashmap_t,
                            mut key: *const std::os::raw::c_char,
                            mut value: *mut std::os::raw::c_void) {
    let mut cell: *mut hashcell_t =
        (*hm).cell.as_mut_ptr().offset((hm_hash(key) &
                                            0xff as std::os::raw::c_int as
                                                std::os::raw::c_ulong) as isize);
    let mut i: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*cell).c {
        if strcmp(key, (*(*cell).e.offset(i as isize)).k) == 0 {
            let ref mut fresh1 = (*(*cell).e.offset(i as isize)).v;
            *fresh1 = value;
            return
        }
        i = i.wrapping_add(1)
    }
    (*cell).e =
        realloc((*cell).e as *mut std::os::raw::c_void,
                (::std::mem::size_of::<hashentry_t>() as
                     std::os::raw::c_ulong).wrapping_mul((*cell).c.wrapping_add(1 as
                                                                            std::os::raw::c_int
                                                                            as
                                                                            std::os::raw::c_ulong)))
            as *mut hashentry_t;
    let ref mut fresh2 = (*(*cell).e.offset((*cell).c as isize)).k;
    *fresh2 = strclone(key);
    let ref mut fresh3 = (*(*cell).e.offset((*cell).c as isize)).v;
    *fresh3 = value;
    (*cell).c = (*cell).c.wrapping_add(1);
}