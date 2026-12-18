pub unsafe extern "C" fn version_etc_va(
    mut stream: *mut FILE,
    mut command_name: *const libc::c_char,
    mut package: *const libc::c_char,
    mut version: *const libc::c_char,
    mut authors: ::core::ffi::VaList,
) {
    let mut n_authors: size_t = 0;
    let mut authtab: [*const libc::c_char; 10] = [0 as *const libc::c_char; 10];
    n_authors = 0 as libc::c_int as size_t;
    while n_authors < 10 as libc::c_int as libc::c_ulong
        && {
            authtab[n_authors as usize] = authors.arg::<*const libc::c_char>();
            !(authtab[n_authors as usize]).is_null()
        }
    {
        n_authors = n_authors.wrapping_add(1);
        n_authors;
    }
    version_etc_arn(
        stream,
        command_name,
        package,
        version,
        authtab.as_mut_ptr(),
        n_authors,
    );
}