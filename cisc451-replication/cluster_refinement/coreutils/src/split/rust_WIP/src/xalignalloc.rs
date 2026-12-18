use ::libc;
extern "C" {
    fn aligned_alloc(_: libc::c_ulong, _: libc::c_ulong) -> *mut libc::c_void;
    fn xalloc_die();
}
pub type size_t = libc::c_ulong;
pub type ptrdiff_t = libc::c_long;
pub type idx_t = ptrdiff_t;
#[inline]
fn alignalloc(alignment: usize, size: usize) -> *mut libc::c_void {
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
pub fn xalignalloc(alignment: usize, size: usize) -> *mut libc::c_void {
    let p = alignalloc(alignment, size);
    if p.is_null() {
        unsafe { xalloc_die() };
    }
    p
}
