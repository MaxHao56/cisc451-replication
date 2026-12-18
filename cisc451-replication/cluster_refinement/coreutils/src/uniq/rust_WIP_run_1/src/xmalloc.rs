use ::libc;
extern "C" {
    fn malloc(_: libc::c_ulong) -> *mut libc::c_void;
    fn calloc(_: libc::c_ulong, _: libc::c_ulong) -> *mut libc::c_void;
    fn realloc(_: *mut libc::c_void, _: libc::c_ulong) -> *mut libc::c_void;
    fn reallocarray(
        __ptr: *mut libc::c_void,
        __nmemb: size_t,
        __size: size_t,
    ) -> *mut libc::c_void;
    fn xalloc_die();
    fn __errno_location() -> *mut libc::c_int;
    fn memcpy(
        _: *mut libc::c_void,
        _: *const libc::c_void,
        _: libc::c_ulong,
    ) -> *mut libc::c_void;
    fn strlen(_: *const libc::c_char) -> libc::c_ulong;
}
pub type ptrdiff_t = libc::c_long;
pub type size_t = libc::c_ulong;
pub type idx_t = ptrdiff_t;
pub const DEFAULT_MXFAST: C2RustUnnamed = 128;
pub type C2RustUnnamed = libc::c_uint;
pub const DEFAULT_MXFAST_0: C2RustUnnamed_0 = 128;
pub type C2RustUnnamed_0 = libc::c_uint;
#[inline]
fn irealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    if s as libc::c_ulong <= 18446744073709551615 {
        let new_size = (s | (if s == 0 { 1 } else { 0 })) as libc::c_ulong;
        let p = unsafe { realloc(p, new_size) };
        p
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}
#[inline]
fn icalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    if u64::MAX < n as u64 {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        let n = 0;
    }
    if u64::MAX < s as u64 {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        let s = 0;
    }
    unsafe { calloc(n as usize as u64, s as usize as u64) }
}
#[inline]
fn ireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    if (n as u64) <= u64::MAX && (s as u64) <= u64::MAX {
        let mut nx: usize = n as usize;
        let mut sx: usize = s as usize;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        unsafe { reallocarray(p, nx as u64, sx as u64) }
    } else {
        _gl_alloc_nomem()
    }
}
#[cold]
#[inline]
fn _gl_alloc_nomem() -> *mut libc::c_void {
    unsafe {
        *__errno_location() = 12;
    }
    std::ptr::null_mut()
}
#[inline]
fn imalloc(s: i64) -> *mut libc::c_void {
    if s >= 0 && (s as u64) <= usize::MAX as u64 {
        unsafe { malloc(s as libc::c_ulong) }
    } else {
        _gl_alloc_nomem()
    }
}
unsafe extern "C" fn check_nonnull(mut p: *mut libc::c_void) -> *mut libc::c_void {
    if p.is_null() {
        xalloc_die();
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn xmalloc(mut s: size_t) -> *mut libc::c_void {
    return check_nonnull(malloc(s));
}
#[no_mangle]
pub unsafe extern "C" fn ximalloc(mut s: idx_t) -> *mut libc::c_void {
    return check_nonnull(imalloc(s));
}
#[no_mangle]
pub unsafe extern "C" fn xcharalloc(mut n: size_t) -> *mut libc::c_char {
    return (if ::core::mem::size_of::<libc::c_char>() as libc::c_ulong
        == 1 as libc::c_int as libc::c_ulong
    {
        xmalloc(n)
    } else {
        xnmalloc(n, ::core::mem::size_of::<libc::c_char>() as libc::c_ulong)
    }) as *mut libc::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn xrealloc(
    mut p: *mut libc::c_void,
    mut s: size_t,
) -> *mut libc::c_void {
    let mut r: *mut libc::c_void = realloc(p, s);
    if r.is_null() && (p.is_null() || s != 0) {
        xalloc_die();
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn xirealloc(
    mut p: *mut libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    return check_nonnull(irealloc(p, s));
}
#[no_mangle]
pub unsafe extern "C" fn xreallocarray(
    mut p: *mut libc::c_void,
    mut n: size_t,
    mut s: size_t,
) -> *mut libc::c_void {
    let mut r: *mut libc::c_void = reallocarray(p, n, s);
    if r.is_null() && (p.is_null() || n != 0 && s != 0) {
        xalloc_die();
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn xireallocarray(
    mut p: *mut libc::c_void,
    mut n: idx_t,
    mut s: idx_t,
) -> *mut libc::c_void {
    return check_nonnull(ireallocarray(p, n, s));
}
#[no_mangle]
pub unsafe extern "C" fn xnmalloc(mut n: size_t, mut s: size_t) -> *mut libc::c_void {
    return xreallocarray(0 as *mut libc::c_void, n, s);
}
#[no_mangle]
pub fn xinmalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { xireallocarray(std::ptr::null_mut(), n, s) }
}
#[no_mangle]
pub fn x2realloc(
    p: *mut libc::c_void,
    ps: &mut size_t,
) -> *mut libc::c_void {
    x2nrealloc(p, ps, 1 as size_t)
}
#[no_mangle]
pub fn x2nrealloc(
    p: *mut libc::c_void,
    pn: &mut size_t,
    s: size_t,
) -> *mut libc::c_void {
    let mut n: size_t = *pn;
    if p.is_null() {
        if n == 0 {
            n = (DEFAULT_MXFAST as usize).wrapping_div(s as usize) as size_t;
            n = n.wrapping_add((n == 0) as usize as size_t) as size_t;
        }
    } else {
        n = match n.checked_add(n.wrapping_shr(1).wrapping_add(1)) {
            Some(val) => val,
            None => {
                unsafe { xalloc_die() };
                return std::ptr::null_mut();
            }
        };
    }
    let p = unsafe { xreallocarray(p, n, s) };
    *pn = n;
    return p;
}
#[no_mangle]
pub fn xpalloc(
    pa: *mut libc::c_void,
    pn: &mut idx_t,
    n_incr_min: idx_t,
    n_max: ptrdiff_t,
    s: idx_t,
) -> *mut libc::c_void {
    let n0: idx_t = *pn;
    let mut n: idx_t = 0;

    n = match n0.checked_add(n0.wrapping_shr(1)) {
        Some(val) => val,
        None => idx_t::MAX,
    };

    if 0 <= n_max && n_max < n as ptrdiff_t {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t = 0;
    let adjusted_nbytes: idx_t = if let Some(product) = n.checked_mul(s) {
        if product < DEFAULT_MXFAST_0 as idx_t {
            DEFAULT_MXFAST_0 as idx_t
        } else {
            0
        }
    } else {
        if (idx_t::MAX as u64) < (u64::MAX) {
            idx_t::MAX
        } else {
            -1
        }
    };

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    }

    if pa.is_null() {
        *pn = 0;
    }

    if let Some(sum) = n0.checked_add(n_incr_min) {
        if n - n0 < n_incr_min && (sum > n_max as idx_t || sum < n) {
            unsafe { xalloc_die() };
        }
    } else {
        unsafe { xalloc_die() };
    }

    let pa = unsafe { xrealloc(pa, nbytes as size_t) };
    *pn = n;
    return pa;
}
#[no_mangle]
fn xzalloc(s: usize) -> *mut libc::c_void {
    unsafe { xcalloc(s.try_into().unwrap(), 1) }
}
#[no_mangle]
pub fn xizalloc(s: idx_t) -> *mut libc::c_void {
    xicalloc(s, 1)
}
#[no_mangle]
pub fn xcalloc(n: size_t, s: size_t) -> *mut libc::c_void {
    unsafe { check_nonnull(calloc(n, s)) }
}
#[no_mangle]
pub fn xicalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(icalloc(n, s)) }
}
#[no_mangle]
pub fn xmemdup(p: *const u8, s: usize) -> *mut u8 {
    let new_ptr = unsafe { xmalloc(s.try_into().unwrap()) as *mut u8 };
    unsafe {
        std::ptr::copy_nonoverlapping(p, new_ptr, s);
    }
    new_ptr
}
#[no_mangle]
pub fn ximemdup(p: *const u8, s: idx_t) -> *mut u8 {
    let new_ptr = unsafe { ximalloc(s) as *mut u8 };
    unsafe {
        std::ptr::copy_nonoverlapping(p, new_ptr, s as usize);
    }
    new_ptr
}
#[no_mangle]
pub fn ximemdup0(p: *const std::ffi::c_void, s: idx_t) -> *mut i8 {
    let result = unsafe { ximalloc(s + 1) as *mut i8 };
    unsafe {
        *result.offset(s as isize) = 0;
        memcpy(result as *mut std::ffi::c_void, p, s as u64);
    }
    result
}
#[no_mangle]
pub fn xstrdup(string: *const i8) -> *mut i8 {
    let len = unsafe { strlen(string) };
    let new_ptr = xmemdup(string as *const u8, (len + 1).try_into().unwrap()) as *mut i8;
    new_ptr
}
