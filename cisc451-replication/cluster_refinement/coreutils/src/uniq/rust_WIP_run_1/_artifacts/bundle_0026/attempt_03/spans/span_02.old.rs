unsafe extern "C" fn strict_posix2() -> bool {
    let mut posix_ver: libc::c_int = posix2_version();
    return 200112 as libc::c_int <= posix_ver && posix_ver < 200809 as libc::c_int;
}