unsafe extern "C" fn c32isprint(mut wc: wint_t) -> libc::c_int {
    return iswprint(wc);
}