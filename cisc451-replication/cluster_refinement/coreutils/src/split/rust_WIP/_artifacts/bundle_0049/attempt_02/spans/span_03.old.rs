pub unsafe extern "C" fn xalignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    let mut p: *mut libc::c_void = alignalloc(alignment, size);
    if p.is_null() {
        xalloc_die();
    }
    return p;
}