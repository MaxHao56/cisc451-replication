unsafe extern "C" fn wd_hasher(
    mut entry: *const libc::c_void,
    mut tabsize: size_t,
) -> size_t {
    let mut spec: *const File_spec = entry as *const File_spec;
    return ((*spec).wd as libc::c_ulong).wrapping_rem(tabsize);
}