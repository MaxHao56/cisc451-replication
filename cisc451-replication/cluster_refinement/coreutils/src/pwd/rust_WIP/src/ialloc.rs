use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn malloc(_: libc::c_ulong) -> *mut libc::c_void;
    fn calloc(_: libc::c_ulong, _: libc::c_ulong) -> *mut libc::c_void;
    fn realloc(_: *mut libc::c_void, _: libc::c_ulong) -> *mut libc::c_void;
    fn reallocarray(
        __ptr: *mut libc::c_void,
        __nmemb: size_t,
        __size: size_t,
    ) -> *mut libc::c_void;
}
pub type ptrdiff_t = libc::c_long;
pub type size_t = libc::c_ulong;
pub type idx_t = ptrdiff_t;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn ireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    if n <= i64::MAX as idx_t && s <= i64::MAX as idx_t {
        let mut nx = n as usize;
        let mut sx = s as usize;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        let p = unsafe { reallocarray(p, nx as u64, sx as u64) };
        return p;
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn icalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    if n > i64::MAX as idx_t {
        if s != 0 {
            return unsafe { _gl_alloc_nomem() };
        }
        let n = 0;
    }
    if s > i64::MAX as idx_t {
        if n != 0 {
            return unsafe { _gl_alloc_nomem() };
        }
        let s = 0;
    }
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = (s | (if s == 0 { 1 } else { 0 })) as u64;
        unsafe {
            realloc(p, size)
        }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn imalloc(s: idx_t) -> *mut libc::c_void {
    if (s as u64) <= u64::MAX {
        unsafe {
            malloc(s as u64)
        }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[cold]
#[inline]
#[linkage = "external"]
pub fn _gl_alloc_nomem() -> *mut libc::c_void {
    unsafe {
        *__errno_location() = 12;
    }
    std::ptr::null_mut()
}
