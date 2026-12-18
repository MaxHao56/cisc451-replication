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
    if n <= isize::MAX as idx_t && s <= isize::MAX as idx_t {
        let mut nx = n as usize;
        let mut sx = s as usize;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        unsafe {
            p = reallocarray(p, nx.try_into().unwrap(), sx.try_into().unwrap());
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
#[no_mangle]
pub fn icalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    if (u64::MAX) < n as u64 {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        let n = 0 as idx_t;
    }
    if (u64::MAX) < s as u64 {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        let s = 0 as idx_t;
    }
    let n_usize = n as usize;
    let s_usize = s as usize;
    unsafe { calloc(n_usize.try_into().unwrap(), s_usize.try_into().unwrap()) }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = (s | (if s == 0 { 1 } else { 0 })) as usize;
        unsafe {
            realloc(p, size.try_into().unwrap())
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
            malloc((s as usize).try_into().unwrap())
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
