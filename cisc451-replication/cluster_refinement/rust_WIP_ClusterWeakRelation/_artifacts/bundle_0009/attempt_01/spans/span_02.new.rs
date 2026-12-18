pub unsafe extern "C" fn alignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    let max_size_t = usize::max_value() as idx_t;

    let alignment = if (usize::max_value() as idx_t) < alignment {
        max_size_t
    } else {
        alignment
    };

