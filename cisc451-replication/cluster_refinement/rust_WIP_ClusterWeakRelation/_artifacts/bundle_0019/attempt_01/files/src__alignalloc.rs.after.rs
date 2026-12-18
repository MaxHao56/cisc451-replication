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
pub unsafe extern "C" fn alignalloc(
    mut alignment: idx_t,
    mut size: idx_t,
) -> *mut libc::c_void {
    let max_size_t = usize::max_value() as idx_t;

    let alignment = if (usize::max_value() as idx_t) < alignment {
        max_size_t
    } else {
        alignment
    };

    let size = if (usize::max_value() as idx_t) < size {
        max_size_t
    } else {
        size
    };

    aligned_alloc((alignment as usize).try_into().unwrap(), (size as usize).try_into().unwrap())
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn alignfree(mut ptr: *mut libc::c_void) {
    free(ptr);
}
