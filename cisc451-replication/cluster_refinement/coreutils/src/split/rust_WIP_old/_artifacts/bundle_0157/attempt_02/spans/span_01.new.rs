unsafe extern "C" fn alignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    if usize::MAX < alignment as usize {
        alignment = usize::MAX as idx_t;
    }
    if usize::MAX < size as usize {
        size = usize::MAX as idx_t;
    }
    aligned_alloc((alignment as usize).try_into().unwrap(), (size as usize).try_into().unwrap())
}