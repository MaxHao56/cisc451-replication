use ::libc;
extern "C" {
    fn free(_: *mut libc::c_void);
    fn aligned_alloc(_: libc::c_ulong, _: libc::c_ulong) -> *mut libc::c_void;
}
pub type size_t = libc::c_ulong;
pub type ptrdiff_t = libc::c_long;
pub type idx_t = ptrdiff_t;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn alignalloc(alignment: idx_t, size: idx_t) -> *mut libc::c_void {
    let mut alignment = alignment;
    let mut size = size;

    if usize::MAX < alignment as usize {
        alignment = usize::MAX as idx_t;
    }
    if usize::MAX < size as usize {
        size = usize::MAX as idx_t;
    }

    aligned_alloc(alignment as libc::c_ulong, size as libc::c_ulong)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn alignfree(ptr: *mut libc::c_void) {
    libc::free(ptr);
}
