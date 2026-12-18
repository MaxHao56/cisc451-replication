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
    if n as u64 <= u64::MAX && s as u64 <= u64::MAX {
        let mut nx = n as usize;
        let mut sx = s as usize;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        unsafe {
            reallocarray(p, nx.try_into().unwrap(), sx.try_into().unwrap())
        }
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if (18446744073709551615 as libc::c_ulong) < n as libc::c_ulong {
        if s != 0 as libc::c_int as libc::c_long {
            return _gl_alloc_nomem();
        }
        n = 0 as libc::c_int as idx_t;
    }
    if (18446744073709551615 as libc::c_ulong) < s as libc::c_ulong {
        if n != 0 as libc::c_int as libc::c_long {
            return _gl_alloc_nomem();
        }
        s = 0 as libc::c_int as idx_t;
    }
    return calloc(n as libc::c_ulong, s as libc::c_ulong);
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = if s == 0 { 1 } else { s as libc::size_t };
        let p = unsafe { realloc(p, size.try_into().unwrap()) };
        p
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s <= usize::MAX as idx_t {
        unsafe { malloc((s as usize).try_into().unwrap()) }
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[no_mangle]
#[cold]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn _gl_alloc_nomem() -> *mut libc::c_void {
    *__errno_location() = 12 as libc::c_int;
    return 0 as *mut libc::c_void;
}
