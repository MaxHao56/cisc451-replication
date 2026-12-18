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
#[no_mangle]
pub fn ireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    if n <= isize::MAX as idx_t && s <= isize::MAX as idx_t {
        let (nx, sx) = (n as usize, s as usize);
        let (nx, sx) = if n == 0 || s == 0 {
            (1, 1)
        } else {
            (nx, sx)
        };
        unsafe { reallocarray(p, nx as u64, sx as u64) }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
fn icalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    if libc::uintmax_t::MAX < n as libc::uintmax_t {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        return unsafe { calloc(0, 0) };
    }
    if libc::uintmax_t::MAX < s as libc::uintmax_t {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        return unsafe { calloc(0, 0) };
    }
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = (s | (if s == 0 { 1 } else { 0 })) as usize;
        unsafe {
            realloc(p, size as u64)
        }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
fn imalloc(s: idx_t) -> *mut libc::c_void {
    if (s as u64) <= u64::MAX {
        unsafe {
            malloc((s as usize) as u64)
        }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[cold]
#[inline]
#[linkage = "external"]
fn _gl_alloc_nomem() -> *mut libc::c_void {
    unsafe {
        *__errno_location() = 12;
    }
    std::ptr::null_mut()
}
