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
    check_nonnull(irealloc(p, s))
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
pub unsafe extern "C" fn xpalloc(
    mut pa: *mut libc::c_void,
    mut pn: *mut idx_t,
    mut n_incr_min: idx_t,
    mut n_max: ptrdiff_t,
    mut s: idx_t,
) -> *mut libc::c_void {
    let mut n0: idx_t = *pn;
    let mut n: idx_t = 0;
    let (mut n_temp, overflow) = n0.overflowing_add(n0 >> 1);
    n = n_temp;
    if overflow {
        n = i64::MAX as idx_t;
    }
    if 0 <= n_max && n_max < n as ptrdiff_t {
        n = n_max as idx_t;
    }

    let mut nbytes: idx_t = 0;
    let adjusted_nbytes = if idx_t::MIN < -1
        && ((if true { 0 } else { n }) - 1) < 0
        && ((if true { 0 } else { s }) - 1) < 0
        && (if s < 0 {
            if n < 0 {
                if ((if true { 0 } else { -(1 as i32) as idx_t + s }) - 1) < 0 {
                    (n < -(1 as i32) as idx_t / s) as i32
                } else {
                    ((if (if (if ((if true { 0 } else { s }) - 1) < 0 {
                        !(((((if true { 0 } else { s }) + 1)
                            << (core::mem::size_of::<idx_t>() as u64).wrapping_mul(8).wrapping_sub(2))
                            - 1)
                            * 2
                            + 1)
                    } else {
                        if true { 0 } else { s }
                    }) < 0
                    {
                        (s < -(if ((if true { 0 } else { s }) - 1) < 0 {
                            ((((if true { 0 } else { s }) + 1)
                                << (core::mem::size_of::<idx_t>() as u64).wrapping_mul(8).wrapping_sub(2))
                                - 1)
                                * 2
                                + 1
                        } else {
                            if true { 0 } else { s }
                        })) as i32
                    } else {
                        (0 < s) as i32
                    }) != 0
                    {
                        if true { 0 } else { s } + -(1 as i32) as idx_t
                            >> (core::mem::size_of::<idx_t>() as u64).wrapping_mul(8).wrapping_sub(1)
                    } else {
                        -(1 as i32) as idx_t / -s
                    }) <= -(1 as i32) as i64 - n) as i32
                }
            } else {
                if (if (if ((if true { 0 } else { s + 0 }) - 1) < 0 {
                    !(((((if true { 0 } else { s + 0 }) + 1)
                        << (core::mem::size_of::<i64>() as u64).wrapping_mul(8).wrapping_sub(2))
                        - 1)
                        * 2
                        + 1)
                } else {
                    if true { 0 } else { s + 0 }
                }) < 0
                {
                    (s + 0 < -(if ((if true { 0 } else { s + 0 }) - 1) < 0 {
                        ((((if true { 0 } else { s + 0 }) + 1)
                            << (core::mem::size_of::<i64>() as u64).wrapping_mul(8).wrapping_sub(2))
                            - 1)
                            * 2
                            + 1
                    } else {
                        if true { 0 } else { s + 0 }
                    })) as i32
                } else {
                    (0 < s + 0) as i32
                }) != 0
                    && s == -(1 as i32) as i64
                {
                    if ((if true { 0 } else { n }) - 1) < 0 {
                        (0 < n + 0) as i32
                    } else {
                        (0 < n && (-(1 as i32) as i64 - 0) < n - 1) as i32
                    }
                } else {
                    (0 / s < n) as i32
                }
            }
        } else {
            if s == 0 {
                0
            } else {
                if n < 0 {
                    if (if (if ((if true { 0 } else { n + 0 }) - 1) < 0 {
                        !(((((if true { 0 } else { n + 0 }) + 1)
                            << (core::mem::size_of::<i64>() as u64).wrapping_mul(8).wrapping_sub(2))
                            - 1)
                            * 2
                            + 1)
                    } else {
                        if true { 0 } else { n + 0 }
                    }) < 0
                    {
                        (n + 0 < -(if ((if true { 0 } else { n + 0 }) - 1) < 0 {
                            ((((if true { 0 } else { n + 0 }) + 1)
                                << (core::mem::size_of::<i64>() as u64).wrapping_mul(8).wrapping_sub(2))
                                - 1)
                                * 2
                                + 1
                        } else {
                            if true { 0 } else { n + 0 }
                        })) as i32
                    } else {
                        (0 < n + 0) as i32
                    }) != 0
                        && n == -(1 as i32) as i64
                    {
                        if ((if true { 0 } else { s }) - 1) < 0 {
                            (0 < s + 0) as i32
                        } else {
                            ((-(1 as i32) as i64 - 0) < s - 1) as i32
                        }
                    } else {
                        (0 / n < s) as i32
                    }
                } else {
                    (-(1 as i32) as idx_t / s < n) as i32
                }
            }
        }) != 0
    {
        let (temp, overflow) = n.overflowing_mul(s);
        nbytes = temp;
        if overflow {
            if (i64::MAX as u64) < u64::MAX {
                i64::MAX as u64
            } else {
                u64::MAX
            };
        } else {
            if nbytes < DEFAULT_MXFAST_0 as i32 as i64 {
                DEFAULT_MXFAST_0 as i32
            } else {
                0
            }
        }
    } else {
        let (temp, overflow) = n.overflowing_mul(s);
        nbytes = temp;
        if overflow {
            if (i64::MAX as u64) < u64::MAX {
                i64::MAX as u64
            } else {
                u64::MAX
            };
        } else {
            if nbytes < DEFAULT_MXFAST_0 as i32 as i64 {
                DEFAULT_MXFAST_0 as i32
            } else {
                0
            }
        }
    } as idx_t;

    let mut adjusted_nbytes: idx_t = (if (if nbytes < DEFAULT_MXFAST_0 as i32 as i64 {
        DEFAULT_MXFAST_0 as i32
    } else {
        0
    }) as u64 != 0
    {
        (if (i64::MAX as u64) < u64::MAX {
            i64::MAX as u64
        } else {
            u64::MAX
        })
    } else {
        (if nbytes < DEFAULT_MXFAST_0 as i32 as i64 {
            DEFAULT_MXFAST_0 as i32
        } else {
            0
        }) as u64
    }) as idx_t;

    if adjusted_nbytes != 0 {
        n = adjusted_nbytes / s;
        nbytes = adjusted_nbytes - adjusted_nbytes % s;
    }

    if pa.is_null() {
        *pn = 0;
    }

    if n - n0 < n_incr_min
        && {
            let (fresh12, fresh13) = n0.overflowing_add(n_incr_min);
            n = fresh12;
            fresh13
                || 0 <= n_max && n_max < n as ptrdiff_t
                || (idx_t::MIN < -1
                    && ((if true { 0 } else { n }) - 1) < 0
                    && ((if true { 0 } else { s }) - 1) < 0
                    && (if s < 0 {
                        if n < 0 {
                            if ((if true { 0 } else { -(1 as i32) as idx_t + s }) - 1) < 0 {
                                (n < -(1 as i32) as idx_t / s) as i32
                            } else {
                                ((if (if (if ((if true { 0 } else { s }) - 1) < 0 {
                                    !(((((if true { 0 } else { s }) + 1)
                                        << (core::mem::size_of::<idx_t>() as u64)
                                            .wrapping_mul(8)
                                            .wrapping_sub(2))
                                        - 1)
                                        * 2
                                        + 1)
                                } else {
                                    if true { 0 } else { s }
                                }) < 0
                                {
                                    (s < -(if ((if true { 0 } else { s }) - 1) < 0 {
                                        ((((if true { 0 } else { s }) + 1)
                                            << (core::mem::size_of::<idx_t>() as u64)
                                                .wrapping_mul(8)
                                                .wrapping_sub(2))
                                            - 1)
                                            * 2
                                            + 1
                                    } else {
                                        if true { 0 } else { s }
                                    })) as i32
                                } else {
                                    (0 < s) as i32
                                }) != 0
                                {
                                    if true { 0 } else { s } + -(1 as i32) as idx_t
                                        >> (core::mem::size_of::<idx_t>() as u64)
                                            .wrapping_mul(8)
                                            .wrapping_sub(1)
                                } else {
                                    -(1 as i32) as idx_t / -s
                                }) <= -(1 as i32) as i64 - n) as i32
                            }
                        } else {
                            if (if (if ((if true { 0 } else { s + 0 }) - 1) < 0 {
                                !(((((if true { 0 } else { s + 0 }) + 1)
                                    << (core::mem::size_of::<i64>() as u64)
                                        .wrapping_mul(8)
                                        .wrapping_sub(2))
                                    - 1)
                                    * 2
                                    + 1)
                            } else {
                                if true { 0 } else { s + 0 }
                            }) < 0
                            {
                                (s + 0 < -(if ((if true { 0 } else { s + 0 }) - 1) < 0 {
                                    ((((if true { 0 } else { s + 0 }) + 1)
                                        << (core::mem::size_of::<i64>() as u64)
                                            .wrapping_mul(8)
                                            .wrapping_sub(2))
                                        - 1)
                                        * 2
                                        + 1
                                } else {
                                    if true { 0 } else { s + 0 }
                                })) as i32
                            } else {
                                (0 < s + 0) as i32
                            }) != 0
                                && s == -(1 as i32) as i64
                            {
                                if ((if true { 0 } else { n }) - 1) < 0 {
                                    (0 < n + 0) as i32
                                } else {
                                    (0 < n && (-(1 as i32) as i64 - 0) < n - 1) as i32
                                }
                            } else {
                                (0 / s < n) as i32
                            }
                        }
                    } else {
                        if s == 0 {
                            0
                        } else {
                            if n < 0 {
                                if (if (if ((if true { 0 } else { n + 0 }) - 1) < 0 {
                                    !(((((if true { 0 } else { n + 0 }) + 1)
                                        << (core::mem::size_of::<i64>() as u64)
                                            .wrapping_mul(8)
                                            .wrapping_sub(2))
                                        - 1)
                                        * 2
                                        + 1)
                                } else {
                                    if true { 0 } else { n + 0 }
                                }) < 0
                                {
                                    (n + 0 < -(if ((if true { 0 } else { n + 0 }) - 1) < 0 {
                                        ((((if true { 0 } else { n + 0 }) + 1)
                                            << (core::mem::size_of::<i64>() as u64)
                                                .wrapping_mul(8)
                                                .wrapping_sub(2))
                                            - 1)
                                            * 2
                                            + 1
                                    } else {
                                        if true { 0 } else { n + 0 }
                                    })) as i32
                                } else {
                                    (0 < n + 0) as i32
                                }) != 0
                                    && n == -(1 as i32) as i64
                                {
                                    if ((if true { 0 } else { s }) - 1) < 0 {
                                        (0 < s + 0) as i32
                                    } else {
                                        ((-(1 as i32) as i64 - 0) < s - 1) as i32
                                    }
                                } else {
                                    (0 / n < s) as i32
                                }
                            } else {
                                (-(1 as i32) as idx_t / s < n) as i32
                            }
                        }
                    }) != 0)
        }
    {
        xalloc_die();
    }

    pa = xrealloc(pa, nbytes as usize);
    *pn = n;
    pa
}
#[no_mangle]
pub unsafe extern "C" fn xzalloc(s: size_t) -> *mut libc::c_void {
    return xcalloc(s, 1 as size_t);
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
pub unsafe extern "C" fn xmemdup(
    mut p: *const libc::c_void,
    mut s: size_t,
) -> *mut libc::c_void {
    return memcpy(xmalloc(s), p, s);
}
#[no_mangle]
pub unsafe extern "C" fn ximemdup(
    p: *const libc::c_void,
    s: idx_t,
) -> *mut libc::c_void {
    let dest = ximalloc(s);
    memcpy(dest, p, s as libc::c_ulong)
}
#[no_mangle]
pub unsafe extern "C" fn ximemdup0(
    p: *const libc::c_void,
    s: idx_t,
) -> *mut libc::c_char {
    let result = ximalloc(s + 1) as *mut libc::c_char;
    *result.offset(s as isize) = 0;
    memcpy(result as *mut libc::c_void, p, s as libc::c_ulong) as *mut libc::c_char
}
#[no_mangle]
pub unsafe extern "C" fn xstrdup(mut string: *const libc::c_char) -> *mut libc::c_char {
    return xmemdup(
        string as *const libc::c_void,
        (strlen(string)).wrapping_add(1 as libc::c_int as libc::c_ulong),
    ) as *mut libc::c_char;
}
