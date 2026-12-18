unsafe extern "C" fn any_non_regular_fifo(f: *const File_spec, n_files: size_t) -> bool {
    for i in 0..n_files {
        let file = &*f.offset(i as isize);
        if 0 <= file.fd
            && file.mode & 0o170000 != 0o100000
            && file.mode & 0o170000 != 0o10000
        {
            return true;
        }
    }
    false
}
unsafe extern "C" fn tailable_stdin(
    mut f: *const File_spec,
    mut n_files: size_t,
) -> bool {
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
 