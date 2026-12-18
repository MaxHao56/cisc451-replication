unsafe extern "C" fn wd_comparator(
    mut e1: *const libc::c_void,
    mut e2: *const libc::c_void,
) -> bool {
    let mut spec1: *const File_spec = e1 as *const File_spec;
    let mut spec2: *const File_spec = e2 as *const File_spec;
    return (*spec1).wd == (*spec2).wd;
}