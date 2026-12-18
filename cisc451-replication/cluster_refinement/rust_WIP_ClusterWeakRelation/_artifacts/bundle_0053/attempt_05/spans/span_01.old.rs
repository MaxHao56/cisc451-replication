pub unsafe extern "C" fn open_safer(
    mut file: *const libc::c_char,
    mut flags: libc::c_int,
    mut args: ...
) -> libc::c_int {
    let mut mode: mode_t = 0 as libc::c_int as mode_t;
    if flags & 0o100 as libc::c_int != 0 {
        let mut ap: ::core::ffi::VaListImpl;
        ap = args.clone();
        mode = ap.arg::<mode_t>();
    }
    return fd_safer(open(file, flags, mode));
}