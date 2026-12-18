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
pub fn alignalloc(alignment: idx_t, size: idx_t) -> *mut libc::c_void {
    let alignment = alignment.min(usize::MAX as idx_t);
    let size = size.min(usize::MAX as idx_t);
    unsafe { aligned_alloc(alignment as usize, size as usize) }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn alignfree(mut ptr: *mut libc::c_void) {
    free(ptr);
}
