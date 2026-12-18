pub unsafe extern "C" fn mcel_scant(
    p: *const libc::c_char,
    terminator: libc::c_char,
) -> mcel_t {
    if mcel_isbasic(*p) {
        return mcel_ch(*p as u32, 1);
    }
    let mut lim: *const libc::c_char = p.offset(1);
    let mut i: i32 = 0;
    while i < MCEL_LEN_MAX as i32 - 1 {
        lim = lim.offset(if *lim as i32 != terminator as i32 { 1 } else { 0 });
        i += 1;
    }
    mcel_scan(p, lim)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn mcel_scan(
 