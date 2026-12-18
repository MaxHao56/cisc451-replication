pub unsafe extern "C" fn x2nrealloc(
    p: *mut libc::c_void,
    pn: *mut size_t,
    s: size_t,
) -> *mut libc::c_void {
    let mut n: size_t = *pn;
    if p.is_null() {
        if n == 0 {
            n = (DEFAULT_MXFAST as libc::c_int as libc::c_ulong).wrapping_div(s);
            n = n.wrapping_add((n == 0) as libc::c_int as libc::c_ulong);
        }
    } else {
        let (new_n, overflow) = n.overflowing_add(n >> 1 + 1);
        n = new_n;
        if overflow {
            xalloc_die();
        }
    }
    let p = xreallocarray(p, n, s);
    *pn = n;
    p
}
#[no_mangle]
pub unsafe extern "C" fn xpalloc(
    mut pa: *mut libc::c_void,
    mut pn: *mut idx_t,
 