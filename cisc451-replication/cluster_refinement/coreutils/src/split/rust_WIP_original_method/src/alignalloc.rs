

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
pub fn alignalloc(alignment: usize, size: usize) -> *mut libc::c_void {
    let alignment = alignment.min(usize::MAX);
    let size = size.min(usize::MAX);
    unsafe { aligned_alloc(alignment as libc::c_ulong, size as libc::c_ulong) }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn alignfree(ptr: *mut libc::c_void) {
    unsafe {
        libc::free(ptr);
    }
}

