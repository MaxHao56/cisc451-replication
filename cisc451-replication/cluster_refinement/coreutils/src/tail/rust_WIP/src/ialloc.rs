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
pub fn ireallocarray(mut p: *mut libc::c_void, mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if n <= u64::MAX as idx_t && s <= u64::MAX as idx_t {
        let mut nx = n as size_t;
        let mut sx = s as size_t;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        unsafe {
            p = reallocarray(p, nx, sx);
        }
        return p;
    } else {
        unsafe {
            return _gl_alloc_nomem();
        }
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if u64::MAX < n as u64 {
        if s != 0 {
            unsafe {
                return _gl_alloc_nomem();
            }
        }
        n = 0;
    }
    if u64::MAX < s as u64 {
        if n != 0 {
            unsafe {
                return _gl_alloc_nomem();
            }
        }
        s = 0;
    }
    unsafe {
        return calloc(n as libc::c_ulong, s as libc::c_ulong);
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= usize::MAX as u64 {
        let new_size = if s == 0 { 1 } else { s as isize } as usize;
        unsafe { realloc(p, new_size.try_into().unwrap()) }
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s as u64 <= usize::MAX as u64 {
        unsafe { malloc((s as usize).try_into().unwrap()) }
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
        *__errno_location() = libc::ENOMEM;
    }
    std::ptr::null_mut()
}
