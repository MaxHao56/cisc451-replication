pub unsafe extern "C" fn version_etc_va(
    mut stream: *mut FILE,
    mut command_name: *const libc::c_char,
    mut package: *const libc::c_char,
    mut version: *const libc::c_char,
    mut authors: ::core::ffi::VaList,
) {
    let mut n_authors: usize = 0;
    let mut authtab: [*const libc::c_char; 10] = [std::ptr::null(); 10];
    n_authors = 0;
    while n_authors < 10
        && {
            authtab[n_authors as usize] = authors.arg::<*const libc::c_char>();
            !(authtab[n_authors as usize]).is_null()
        }
    {
        n_authors = n_authors.wrapping_add(1);
    }
    version_etc_arn(
        stream,
        command_name,
        package,
        version,
        authtab.as_mut_ptr(),
        n_authors.try_into().unwrap(),
    );
}
#