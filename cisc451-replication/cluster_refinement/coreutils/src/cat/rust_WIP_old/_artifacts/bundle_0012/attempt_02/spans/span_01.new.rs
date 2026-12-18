pub fn version_etc_ar(
    mut stream: *mut FILE,
    command_name: *const libc::c_char,
    package: *const libc::c_char,
    version: *const libc::c_char,
    authors: *const *const libc::c_char,
) {
    let mut n_authors: usize = 0;
    while unsafe { !(*authors.offset(n_authors as isize)).is_null() } {
        n_authors = n_authors.wrapping_add(1);
    }
    unsafe { version_etc_arn(stream, command_name, package, version, authors, n_authors.try_into().unwrap()) };
}
#[no_mangle]
p