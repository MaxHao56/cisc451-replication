use ::libc;
extern "C" {
    fn aligned_alloc(_: libc::c_ulong, _: libc::c_ulong) -> *mut libc::c_void;
    fn xalloc_die();
}
pub type size_t = libc::c_ulong;
pub type ptrdiff_t = libc::c_long;
pub type idx_t = ptrdiff_t;
#[inline]
unsafe extern "C" fn alignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    if usize::MAX < alignment as usize {
        alignment = usize::MAX as idx_t;
    }
    if usize::MAX < size as usize {
        size = usize::MAX as idx_t;
    }
    aligned_alloc((alignment as usize).try_into().unwrap(), (size as usize).try_into().unwrap())
}
#[no_mangle]
pub unsafe extern "C" fn xalignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    let mut p: *mut libc::c_void = alignalloc(alignment, size);
    if p.is_null() {
        xalloc_die();
    }
    return p;
}
