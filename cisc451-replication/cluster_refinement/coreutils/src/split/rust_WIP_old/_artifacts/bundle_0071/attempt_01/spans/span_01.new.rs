pub unsafe extern "C" fn version_etc(
    mut stream: *mut FILE,
    mut command_name: *const libc::c_char,
    mut package: *const libc::c_char,
    mut version: *const libc::c_char,
    args: ...
) {
    let authors = args;
    version_etc_va(stream, command_name, package, version, authors);
}
#