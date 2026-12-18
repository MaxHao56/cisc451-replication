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
unsafe extern "C" fn irealloc(
    mut p: *mut libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    if s as libc::c_ulong <= 18446744073709551615 as libc::c_ulong {
        p = realloc(p, (s | (s == 0) as libc::c_int as libc::c_long) as libc::c_ulong);
        return p;
    } else {
        return _gl_alloc_nomem()
    };
}
#[inline]
unsafe extern "C" fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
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
#[inline]
unsafe extern "C" fn ireallocarray(
    mut p: *mut libc::c_void,
    mut n: idx_t,
    mut s: idx_t,
) -> *mut libc::c_void {
    if n as libc::c_ulong <= 18446744073709551615 as libc::c_ulong
        && s as libc::c_ulong <= 18446744073709551615 as libc::c_ulong
    {
        let mut nx: size_t = n as size_t;
        let mut sx: size_t = s as size_t;
        if n == 0 as libc::c_int as libc::c_long || s == 0 as libc::c_int as libc::c_long
        {
            sx = 1 as libc::c_int as size_t;
            nx = sx;
        }
        p = reallocarray(p, nx, sx);
        return p;
    } else {
        return _gl_alloc_nomem()
    };
}
#[cold]
#[inline]
unsafe extern "C" fn _gl_alloc_nomem() -> *mut libc::c_void {
    *__errno_location() = 12 as libc::c_int;
    return 0 as *mut libc::c_void;
}
#[inline]
unsafe extern "C" fn imalloc(mut s: idx_t) -> *mut libc::c_void {
    return if s as libc::c_ulong <= 18446744073709551615 as libc::c_ulong {
        malloc(s as libc::c_ulong)
    } else {
        _gl_alloc_nomem()
    };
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
pub fn xcharalloc(n: usize) -> *mut libc::c_char {
    if std::mem::size_of::<libc::c_char>() == 1 {
        unsafe { xmalloc(n.try_into().unwrap()) as *mut libc::c_char }
    } else {
        unsafe { xnmalloc(n.try_into().unwrap(), std::mem::size_of::<libc::c_char>().try_into().unwrap()) as *mut libc::c_char }
    }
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
pub fn x2realloc(mut p: *mut libc::c_void, mut ps: *mut size_t) -> *mut libc::c_void {
    unsafe { x2nrealloc(p, ps, 1) }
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
    let mut n = match n0.checked_add(n0 >> 1) {
        Some(val) => val,
        None => idx_t::MAX,
    };

    if 0 <= n_max && n_max < n as ptrdiff_t {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t;
    let adjusted_nbytes = match n.checked_mul(s) {
        Some(bytes) => {
            nbytes = bytes;
            0
        }
        None => {
            nbytes = 0;
            if nbytes < DEFAULT_MXFAST_0 as idx_t {
                DEFAULT_MXFAST_0 as u64 as idx_t
            } else {
                0
            }
        }
    };

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    } else {
        nbytes = match n.checked_mul(s) {
            Some(bytes) => bytes,
            None => {
                xalloc_die();
                return pa;
            }
        };
    }

    if pa.is_null() {
        unsafe { *pn = 0 };
    }

    if n - n0 < n_incr_min {
        n = match n0.checked_add(n_incr_min) {
            Some(val) => val,
            None => {
                xalloc_die();
                return pa;
            }
        };

        if 0 <= n_max && n_max < n as ptrdiff_t {
            xalloc_die();
            return pa;
        }

        if n.checked_mul(s).is_none() {
            xalloc_die();
            return pa;
        }
    }

    let pa = xrealloc(pa, nbytes as usize);
    unsafe { *pn = n };
    pa
}
#[no_mangle]
pub fn xzalloc(s: usize) -> *mut libc::c_void {
    unsafe { xcalloc(s.try_into().unwrap(), 1) }
}
#[no_mangle]
pub fn xizalloc(s: idx_t) -> *mut libc::c_void {
    unsafe { xicalloc(s, 1) }
}
#[no_mangle]
pub unsafe extern "C" fn xcalloc(mut n: size_t, mut s: size_t) -> *mut libc::c_void {
    return check_nonnull(calloc(n, s));
}
#[no_mangle]
pub unsafe extern "C" fn xicalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    return check_nonnull(icalloc(n, s));
}
#[no_mangle]
pub unsafe extern "C" fn xmemdup(
    mut p: *const libc::c_void,
    mut s: size_t,
) -> *mut libc::c_void {
    return memcpy(xmalloc(s), p, s);
}
#[no_mangle]
pub fn ximemdup(p: *const libc::c_void, s: idx_t) -> *mut libc::c_void {
    let ptr = unsafe { ximalloc(s) };
    if ptr.is_null() {
        return ptr;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(p as *const u8, ptr as *mut u8, s as usize);
    }
    ptr
}
#[no_mangle]
pub fn ximemdup0(p: *const libc::c_void, s: idx_t) -> *mut libc::c_char {
    unsafe {
        let mut result = ximalloc(s + 1) as *mut libc::c_char;
        *result.offset(s as isize) = 0;
        memcpy(result as *mut libc::c_void, p, s as u64);
        result
    }
}
#[no_mangle]
pub fn xstrdup(string: *const libc::c_char) -> *mut libc::c_char {
    let len = unsafe { strlen(string) };
    unsafe {
        xmemdup(
            string as *const libc::c_void,
            len.wrapping_add(1),
        ) as *mut libc::c_char
    }
}
