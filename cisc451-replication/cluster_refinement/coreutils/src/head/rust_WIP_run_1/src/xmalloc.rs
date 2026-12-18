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
fn irealloc(mut p: *mut libc::c_void, mut s: idx_t) -> *mut libc::c_void {
    if (s as u64) <= 18446744073709551615 {
        let size = (s | (if s == 0 { 1 } else { 0 })) as u64;
        unsafe {
            let p = realloc(p, size);
            return p;
        }
    } else {
        return _gl_alloc_nomem();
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
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}
#[inline]
fn ireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    if (n as u64) <= u64::MAX && (s as u64) <= u64::MAX {
        let mut nx: size_t = n as size_t;
        let mut sx: size_t = s as size_t;
        if n == 0 || s == 0 {
            sx = 1 as size_t;
            nx = sx;
        }
        unsafe { reallocarray(p, nx, sx) }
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
fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s <= usize::MAX as idx_t {
        unsafe { malloc((s as usize).try_into().unwrap()) }
    } else {
        _gl_alloc_nomem()
    }
}
fn check_nonnull(p: *mut libc::c_void) -> *mut libc::c_void {
    if p.is_null() {
        unsafe { xalloc_die() };
    }
    p
}
#[no_mangle]
pub fn xmalloc(s: size_t) -> *mut libc::c_void {
    unsafe { check_nonnull(malloc(s)) }
}
#[no_mangle]
pub fn ximalloc(s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(imalloc(s)) }
}
#[no_mangle]
pub fn xcharalloc(n: size_t) -> *mut libc::c_char {
    unsafe {
        if core::mem::size_of::<libc::c_char>() as libc::c_ulong == 1 {
            xmalloc(n) as *mut libc::c_char
        } else {
            xnmalloc(n, core::mem::size_of::<libc::c_char>() as libc::c_ulong) as *mut libc::c_char
        }
    }
}
#[no_mangle]
pub fn xrealloc(p: *mut libc::c_void, s: usize) -> *mut libc::c_void {
    let r = unsafe { realloc(p, s.try_into().unwrap()) };
    if r.is_null() && (!p.is_null() || s != 0) {
        unsafe { xalloc_die() };
    }
    r
}
#[no_mangle]
pub fn xirealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(irealloc(p, s)) }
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
pub unsafe extern "C" fn xinmalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    return xireallocarray(0 as *mut libc::c_void, n, s);
}
#[no_mangle]
pub unsafe extern "C" fn x2realloc(
    mut p: *mut libc::c_void,
    mut ps: *mut size_t,
) -> *mut libc::c_void {
    return x2nrealloc(p, ps, 1 as libc::c_int as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn x2nrealloc(
    mut p: *mut libc::c_void,
    mut pn: *mut size_t,
    mut s: size_t,
) -> *mut libc::c_void {
    let mut n: size_t = *pn;
    if p.is_null() {
        if n == 0 {
            n = (DEFAULT_MXFAST as libc::c_int as libc::c_ulong).wrapping_div(s);
            n = (n as libc::c_ulong)
                .wrapping_add((n == 0) as libc::c_int as libc::c_ulong) as size_t
                as size_t;
        }
    } else {
        let (fresh0, fresh1) = n
            .overflowing_add(
                (n >> 1 as libc::c_int).wrapping_add(1 as libc::c_int as libc::c_ulong),
            );
        *(&mut n as *mut size_t) = fresh0;
        if fresh1 {
            xalloc_die();
        }
    }
    p = xreallocarray(p, n, s);
    *pn = n;
    return p;
}
#[no_mangle]
pub fn xpalloc(
    pa: *mut libc::c_void,
    pn: *mut idx_t,
    n_incr_min: idx_t,
    n_max: ptrdiff_t,
    s: idx_t,
) -> *mut libc::c_void {
    let n0 = unsafe { *pn };
    let mut n: idx_t;
    let (new_n, overflow) = n0.overflowing_add(n0 >> 1);
    n = new_n;
    if overflow {
        n = i64::MAX;
    }

    if 0 <= n_max && n_max < n {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t;
    let adjusted_nbytes: idx_t = if let Some(product) = n.checked_mul(s) {
        if product < DEFAULT_MXFAST_0 as idx_t {
            DEFAULT_MXFAST_0 as idx_t
        } else {
            0
        }
    } else {
        if idx_t::MAX < usize::MAX as idx_t {
            idx_t::MAX
        } else {
            usize::MAX as idx_t
        }
    };

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    } else {
        let (new_nbytes, overflow) = n.overflowing_mul(s);
        nbytes = new_nbytes;
        if overflow {
            unsafe { xalloc_die() };
        }
    }

    if pa.is_null() {
        unsafe { *pn = 0 };
    }

    if let Some(sum) = n0.checked_add(n_incr_min) {
        if n - n0 < n_incr_min && (sum > n || 0 <= n_max && n_max < sum as ptrdiff_t) {
            unsafe { xalloc_die() };
        }
    } else {
        unsafe { xalloc_die() };
    }

    let pa = xrealloc(pa, nbytes as usize);
    unsafe { *pn = n };
    pa
}
#[no_mangle]
pub fn xzalloc(s: usize) -> *mut libc::c_void {
    xcalloc(s.try_into().unwrap(), 1)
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
    unsafe {
        let new_ptr = xmalloc(s.try_into().unwrap()) as *mut u8;
        std::ptr::copy_nonoverlapping(p, new_ptr, s);
        new_ptr
    }
}
#[no_mangle]
fn ximemdup(p: *const libc::c_void, s: idx_t) -> *mut libc::c_void {
    unsafe { memcpy(ximalloc(s), p, (s as usize).try_into().unwrap()) }
}
#[no_mangle]
fn ximemdup0(p: *const libc::c_void, s: idx_t) -> *mut libc::c_char {
    let result = ximalloc(s + 1) as *mut libc::c_char;
    unsafe {
        *result.offset(s as isize) = 0;
    }
    unsafe {
        memcpy(result as *mut libc::c_void, p, (s as usize).try_into().unwrap()) as *mut libc::c_char
    }
}
#[no_mangle]
pub fn xstrdup(string: *const i8) -> *mut i8 {
    let len = unsafe { strlen(string) };
    unsafe {
        xmemdup(
            string as *const u8,
            len.wrapping_add(1) as usize,
        ) as *mut i8
    }
}
