unsafe extern "C" fn c32isblank(mut wc: wint_t) -> libc::c_int {
    return iswblank(wc);
}