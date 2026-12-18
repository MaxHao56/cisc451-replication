pub unsafe extern "C" fn alignalloc(alignment: idx_t, size: idx_t) -> *mut libc::c_void {
    let mut alignment = alignment;
    let mut size = size;

    if usize::MAX < alignment as usize {
        alignment = usize::MAX as idx_t;
    }
    if usize::MAX < size as usize {
        size = usize::MAX as idx_t;
    }

 