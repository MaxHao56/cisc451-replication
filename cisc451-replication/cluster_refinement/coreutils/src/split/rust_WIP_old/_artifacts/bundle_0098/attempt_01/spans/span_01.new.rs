pub unsafe extern "C" fn xalignalloc(
    alignment: idx_t,
    size: idx_t,
) -> *mut libc::c_void {
    let p: *mut libc::c_void = alignalloc(alignment, size);
    if p.is_null() {
        xalloc_die();
    }
    p
}