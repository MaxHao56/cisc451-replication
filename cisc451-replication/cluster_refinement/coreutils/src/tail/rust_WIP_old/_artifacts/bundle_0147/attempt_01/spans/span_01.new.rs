unsafe extern "C" fn wd_hasher(
    entry: *const libc::c_void,
    tabsize: size_t,
) -> size_t {
    let spec: *const File_spec = entry as *const File_spec;
    ((*spec).wd as libc::c_ulong).wrapping_rem(tabsize)
}