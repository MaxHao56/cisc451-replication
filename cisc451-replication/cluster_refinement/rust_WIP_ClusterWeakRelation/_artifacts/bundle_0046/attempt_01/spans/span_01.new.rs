unsafe fn direxists(dir: *const libc::c_char) -> bool {
    let mut buf: stat = std::mem::zeroed();
    stat(dir, &mut buf) == 0
        && buf.st_mode & 0o170000 == 0o40000
}
#[no_mangle]
pub unsafe extern "C" fn path_search(
    mut tmpl: *mut libc::c_char,
    mut tmpl_len: size_t,
    mut dir: *const libc::c_char,
    mut pfx: *const libc::c_char,
    mut try_tmpdir: bool,
) -> libc::c_int {
    let mut d: *const libc::c_char = 0 as *const libc::c_char;
    let mut dlen: size_t = 0;
    let mut plen: size_t = 0;
    let mut add_slash: bool = false;
    if pfx.is_null() || *pfx.offset(0 as libc::c_int as isize) == 0 {
        pfx = b"file\0" as *const u8 as *const libc::c_char;
        plen = 4 as libc::c_int as size_t;
    } else {
        plen = strlen(pfx);
 