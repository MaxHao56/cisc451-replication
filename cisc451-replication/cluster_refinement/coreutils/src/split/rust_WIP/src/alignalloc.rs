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
    let mut alignment = alignment;
    let mut size = size;

    if usize::MAX < alignment {
        alignment = usize::MAX;
    }
    if usize::MAX < size {
        size = usize::MAX;
    }
    unsafe { aligned_alloc(alignment.try_into().unwrap(), size.try_into().unwrap()) }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn alignfree(ptr: *mut libc::c_void) {
    unsafe {
        free(ptr);
    }
}
