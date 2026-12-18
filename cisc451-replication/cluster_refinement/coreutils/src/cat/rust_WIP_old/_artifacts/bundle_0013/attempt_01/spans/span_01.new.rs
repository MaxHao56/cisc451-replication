pub fn version_etc(
    stream: *mut FILE,
    command_name: *const libc::c_char,
    package: *const libc::c_char,
    version: *const libc::c_char,
    args: ...
) {
    unsafe {
        let authors = args.clone();
        version_etc_va(stream, command_name, package, version, authors.as_va_list());
 