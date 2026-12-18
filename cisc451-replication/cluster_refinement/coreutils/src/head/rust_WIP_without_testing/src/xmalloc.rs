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
    if (s as u64) <= u64::MAX {
        let size = if s == 0 { 1 } else { s };
        unsafe {
            realloc(p, size as libc::c_ulong)
        }
    } else {
        _gl_alloc_nomem()
    }
}
#[inline]
fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if u64::MAX < n as u64 {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        n = 0;
    }
    if u64::MAX < s as u64 {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        s = 0;
    }
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}
#[inline]
fn ireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    if n <= i64::MAX as idx_t && s <= i64::MAX as idx_t {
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
    if s <= i64::MAX as idx_t {
        let s_usize = s as usize;
        unsafe {
            malloc(s_usize.try_into().unwrap())
        }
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
pub fn xcharalloc(n: usize) -> *mut i8 {
    if core::mem::size_of::<i8>() as u64 == 1 {
        xmalloc(n.try_into().unwrap()) as *mut i8
    } else {
        xnmalloc(n.try_into().unwrap(), core::mem::size_of::<i8>() as u64) as *mut i8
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
pub fn xireallocarray(p: *mut libc::c_void, n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(ireallocarray(p, n, s)) }
}
#[no_mangle]
pub fn xnmalloc(n: size_t, s: size_t) -> *mut libc::c_void {
    unsafe { xreallocarray(std::ptr::null_mut(), n, s) }
}
#[no_mangle]
pub fn xinmalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { xireallocarray(std::ptr::null_mut(), n, s) }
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
    let (mut fresh2, fresh3) = n0.overflowing_add(n0 >> 1);
    n = fresh2;
    if fresh3 {
        n = i64::MAX;
    }
    if 0 <= n_max && n_max < n as ptrdiff_t {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t;
    let cond = (idx_t::MIN < idx_t::MIN + 1)
        && ((n as i64) - 1 < 0)
        && ((s as i64) - 1 < 0)
        && (if s < 0 {
            if n < 0 {
                if ((idx_t::MIN + s) as i64 - 1) < 0 {
                    (n < idx_t::MIN / s)
                } else {
                    ((s - 1) < 0) || (s < idx_t::MIN.wrapping_neg() / s)
                }
            } else {
                if ((s as i64) - 1) < 0 {
                    (0 < n + 0)
                } else {
                    (0 < n && (i64::MIN - 0) < (n as i64) - 1)
                }
            }
        } else {
            if s == 0 {
                false
            } else {
                (i64::MIN / s < n)
            }
        });
    let temp: i32 = if cond {
        let (fresh8, _fresh9) = n.overflowing_mul(s);
        nbytes = fresh8;
        1
    } else {
        let (fresh10, fresh11) = n.overflowing_mul(s);
        nbytes = fresh10;
        if fresh11 { 1 } else { 0 }
    };

    let limit: idx_t = if (i64::MAX as u64) < u64::MAX {
        i64::MAX as idx_t
    } else {
        u64::MAX as idx_t
    };

    let adjusted_nbytes = if temp != 0 {
        limit
    } else {
        (if nbytes < DEFAULT_MXFAST_0 as i64 {
            DEFAULT_MXFAST_0
        } else {
            0
        }) as idx_t
    };

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    }

    if pa.is_null() {
        unsafe { *pn = 0 };
    }

    if n - n0 < n_incr_min
        && {
            let (fresh12, fresh13) = n0.overflowing_add(n_incr_min);
            n = fresh12;
            fresh13 || 0 <= n_max && n_max < n as ptrdiff_t
                || (idx_t::MIN < idx_t::MIN + 1
                    && ((n as i64) - 1 < 0)
                    && ((s as i64) - 1 < 0)
                    && (if s < 0 {
                        if n < 0 {
                            if ((idx_t::MIN + s) as i64 - 1) < 0 {
                                (n < idx_t::MIN / s)
                            } else {
                                ((s - 1) < 0) || (s < idx_t::MIN.wrapping_neg() / s)
                            }
                        } else {
                            if ((s as i64) - 1) < 0 {
                                (0 < n + 0)
                            } else {
                                (0 < n && (i64::MIN - 0) < (n as i64) - 1)
                            }
                        }
                    } else {
                        if s == 0 {
                            false
                        } else {
                            (i64::MIN / s < n)
                        }
                    }))
        }
    {
        unsafe { xalloc_die() };
    }

    let pa = unsafe { xrealloc(pa, nbytes.try_into().unwrap()) };
    unsafe { *pn = n };
    pa
}
#[no_mangle]
pub fn xzalloc(s: usize) -> *mut libc::c_void {
    unsafe { xcalloc(s.try_into().unwrap(), 1) }
}
#[no_mangle]
pub unsafe extern "C" fn xizalloc(mut s: idx_t) -> *mut libc::c_void {
    return xicalloc(s, 1 as libc::c_int as idx_t);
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
pub fn xmemdup(p: *const libc::c_void, s: size_t) -> *mut libc::c_void {
    unsafe { memcpy(xmalloc(s), p, s) }
}
#[no_mangle]
pub fn ximemdup(p: *const core::ffi::c_void, s: idx_t) -> *mut core::ffi::c_void {
    let dest = ximalloc(s.try_into().unwrap());
    unsafe { memcpy(dest, p, s as u64) }
}
#[no_mangle]
pub fn ximemdup0(p: *const libc::c_void, s: idx_t) -> *mut libc::c_char {
    let mut result = ximalloc((s + 1) as libc::c_long) as *mut libc::c_char;
    unsafe {
        *result.offset(s as isize) = 0;
        memcpy(result as *mut libc::c_void, p, s as libc::c_ulong) as *mut libc::c_char
    }
}
#[no_mangle]
pub fn xstrdup(string: *const libc::c_char) -> *mut libc::c_char {
    unsafe {
        xmemdup(
            string as *const libc::c_void,
            strlen(string).wrapping_add(1),
        ) as *mut libc::c_char
    }
}
