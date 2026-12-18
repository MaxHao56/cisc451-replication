unsafe extern "C" fn wd_comparator(e1: *const libc::c_void, e2: *const libc::c_void) -> bool {
    let spec1: *const File_spec = e1 as *const File_spec;
    let spec2: *const File_spec = e2 as *const File_spec;
    (*spec1).wd == (*spec2).wd
}
unsafe extern "C" fn check_fspec(
    mut fspec: *mut File_spec,
 