pub unsafe extern "C" fn lil_list_append(mut list: lil_list_t,
                                         mut val: lil_value_t) {
    if (*list).c == (*list).cap {
        let mut cap: size_t =
            if (*list).cap != 0 {
                (*list).cap.wrapping_add((*list).cap.wrapping_div(2 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      std::os::raw::c_ulong))
            } else { 32 as std::os::raw::c_int as std::os::raw::c_ulong };
        let mut nv: *mut lil_value_t =
            realloc((*list).v as *mut std::os::raw::c_void,
                    (::std::mem::size_of::<lil_value_t>() as
                         std::os::raw::c_ulong).wrapping_mul(cap)) as
                *mut lil_value_t;
        if nv.is_null() { return }
        (*list).cap = cap;
        (*list).v = nv
    }
    let fresh5 = (*list).c;
    (*list).c = (*list).c.wrapping_add(1);
    let ref mut fresh6 = *(*list).v.offset(fresh5 as isize);
    *fresh6 = val;
}