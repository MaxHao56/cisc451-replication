unsafe extern "C" fn to_uchar(ch: libc::c_char) -> libc::c_uchar {
    ch as libc::c_uchar
}