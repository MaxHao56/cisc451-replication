pub unsafe extern "C" fn lil_free_list(mut list: lil_list_t) {
    let mut i: size_t = 0;
    if list.is_null() { return }
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*list).c {
        lil_free_value(*(*list).v.offset(i as isize));
        i = i.wrapping_add(1)
    }
    free((*list).v as *mut std::os::raw::c_void);
    free(list as *mut std::os::raw::c_void);
}