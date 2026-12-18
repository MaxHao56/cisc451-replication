use std::alloc::alloc;
use std::alloc::Layout;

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
    if (-(1 as libc::c_int) as size_t) < alignment as libc::c_ulong {
        alignment = -(1 as libc::c_int) as size_t as idx_t;
    }
    if (-(1 as libc::c_int) as size_t) < size as libc::c_ulong {
        size = -(1 as libc::c_int) as size_t as idx_t;
    }
    return aligned_alloc(alignment as libc::c_ulong, size as libc::c_ulong);
}
#[no_mangle]
pub fn xalignalloc(alignment: usize, size: usize) -> Option<std::ptr::NonNull<std::mem::MaybeUninit<u8>>> {
    let layout = std::alloc::Layout::from_size_align(size, alignment).ok()?;
    let ptr = unsafe { std::alloc::alloc(layout) };

    if ptr.is_null() {
        unsafe { xalloc_die() };
        None
    } else {
        std::ptr::NonNull::new(ptr.cast::<std::mem::MaybeUninit<u8>>())
    }
}

