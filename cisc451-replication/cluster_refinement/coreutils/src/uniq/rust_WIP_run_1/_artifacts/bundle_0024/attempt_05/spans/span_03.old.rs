unsafe extern "C" fn newline_or_blank(mut g: mcel_t) -> bool {
    return g.ch == '\n' as i32 as libc::c_uint || c32isblank(g.ch) != 0;
}