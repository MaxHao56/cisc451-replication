extern "C" fn c32isprint(wc: wint_t) -> libc::c_int {
    unsafe { iswprint(wc) }
}