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
        let size = (s | (s == 0) as i64) as libc::c_ulong;
        let p = unsafe { realloc(p, size) };
        p
    } else {
        _gl_alloc_nomem()
    }
}
#[inline]
fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if (18446744073709551615) < (n as u64) {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        n = 0;
    }
    if (18446744073709551615) < (s as u64) {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        s = 0;
    }
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}
#[inline]
fn ireallocarray(mut p: *mut libc::c_void, mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if (n as u64) <= 18446744073709551615 && (s as u64) <= 18446744073709551615 {
        let mut nx: usize = n as usize;
        let mut sx: usize = s as usize;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        unsafe {
            p = reallocarray(p, nx.try_into().unwrap(), sx.try_into().unwrap());
        }
        p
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
    if s <= isize::MAX as idx_t {
        unsafe { malloc(s as size_t) }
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
pub fn ximalloc(s: usize) -> *mut u8 {
    let ptr = imalloc(s.try_into().unwrap());
    check_nonnull(ptr) as *mut u8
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
pub fn xrealloc(p: *mut libc::c_void, s: size_t) -> *mut libc::c_void {
    let r = unsafe { realloc(p, s) };
    if r.is_null() && (p.is_null() || s != 0) {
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
pub fn xireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(ireallocarray(p, n, s)) }
}
#[no_mangle]
pub unsafe extern "C" fn xnmalloc(mut n: size_t, mut s: size_t) -> *mut libc::c_void {
    return xreallocarray(0 as *mut libc::c_void, n, s);
}
#[no_mangle]
pub fn xinmalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    xireallocarray(std::ptr::null_mut(), n, s)
}
#[no_mangle]
pub fn x2realloc(
    p: *mut libc::c_void,
    ps: &mut size_t,
) -> *mut libc::c_void {
    x2nrealloc(p, ps, 1)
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
            n = unsafe { (DEFAULT_MXFAST as usize).wrapping_div(s.try_into().unwrap()).try_into().unwrap() };
            n = unsafe { n.wrapping_add(((n == 0) as usize).try_into().unwrap()).try_into().unwrap() };
        }
    } else {
        let (new_n, overflow) = n.overflowing_add(n.wrapping_shr(1).wrapping_add(1));
        n = new_n;
        if overflow {
            unsafe { xalloc_die() };
        }
    }
    let p = unsafe { xreallocarray(p, n, s) };
    *pn = n;
    p
}
#[no_mangle]
fn xpalloc(
    pa: *mut libc::c_void,
    pn: *mut idx_t,
    n_incr_min: idx_t,
    n_max: ptrdiff_t,
    s: idx_t,
) -> *mut libc::c_void {
    let n0 = unsafe { *pn };
    let mut n: idx_t;
    (n, _) = n0.overflowing_add(n0 >> 1);
    if n0.overflowing_add(n0 >> 1).1 {
        n = isize::MAX as idx_t;
    }
    if 0 <= n_max && n_max < n as ptrdiff_t {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t;
    let adjusted_nbytes: idx_t = if n.overflowing_mul(s).1 {
        if (isize::MAX as usize) < usize::MAX {
            isize::MAX as idx_t
        } else {
            usize::MAX as idx_t
        }
    } else {
        nbytes = n * s;
        if nbytes < DEFAULT_MXFAST_0 as idx_t {
            DEFAULT_MXFAST_0 as idx_t
        } else {
            0
        }
    };

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    } else {
        nbytes = n * s;
    }

    if pa.is_null() {
        unsafe { *pn = 0 };
    }

    if n - n0 < n_incr_min {
        let (new_n, overflow) = n0.overflowing_add(n_incr_min);
        if overflow || (0 <= n_max && n_max < new_n as ptrdiff_t) {
            unsafe { xalloc_die() };
        }
        n = new_n;
        nbytes = n * s;
    }

    let pa = xrealloc(pa, nbytes as size_t);
    unsafe { *pn = n };
    pa
}
#[no_mangle]
fn xzalloc(s: size_t) -> *mut libc::c_void {
    xcalloc(s, 1 as libc::c_int as size_t)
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
pub fn xmemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    let new_ptr = xmalloc(s.try_into().unwrap());
    unsafe {
        std::ptr::copy_nonoverlapping(p as *const u8, new_ptr as *mut u8, s);
    }
    new_ptr
}
#[no_mangle]
pub fn ximemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    unsafe {
        memcpy(ximalloc(s) as *mut libc::c_void, p, s.try_into().unwrap())
    }
}
#[no_mangle]
pub fn ximemdup0(p: *const libc::c_void, s: usize) -> *mut libc::c_char {
    let mut result = ximalloc(s + 1) as *mut libc::c_char;
    unsafe {
        *result.add(s) = 0;
        memcpy(result as *mut libc::c_void, p, s.try_into().unwrap()) as *mut libc::c_char
    }
}
#[no_mangle]
pub fn xstrdup(string: *const libc::c_char) -> *mut libc::c_char {
    let len = unsafe { strlen(string) };
    let new_string = xmemdup(
        string as *const libc::c_void,
        len.wrapping_add(1).try_into().unwrap(),
    ) as *mut libc::c_char;
    new_string
}
