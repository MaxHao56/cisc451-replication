use ::libc;
extern "C" {
    fn strchr(_: *const libc::c_char, _: libc::c_int) -> *mut libc::c_char;
    fn __errno_location() -> *mut libc::c_int;
    fn strtoumax(
        __nptr: *const libc::c_char,
        __endptr: *mut *mut libc::c_char,
        __base: libc::c_int,
    ) -> uintmax_t;
    fn __ctype_b_loc() -> *mut *const libc::c_ushort;
    fn __assert_fail(
        __assertion: *const libc::c_char,
        __file: *const libc::c_char,
        __line: libc::c_uint,
        __function: *const libc::c_char,
    ) -> !;
}
pub type __uintmax_t = libc::c_ulong;
pub type uintmax_t = __uintmax_t;
pub type strtol_error = libc::c_uint;
pub const LONGINT_INVALID: strtol_error = 4;
pub const LONGINT_INVALID_SUFFIX_CHAR_WITH_OVERFLOW: strtol_error = 3;
pub const LONGINT_INVALID_SUFFIX_CHAR: strtol_error = 2;
pub const LONGINT_OVERFLOW: strtol_error = 1;
pub const LONGINT_OK: strtol_error = 0;
pub const _ISspace: C2RustUnnamed = 8192;
pub type C2RustUnnamed = libc::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
fn bkm_scale(x: &mut u64, scale_factor: i32) -> strtol_error {
    let mut scaled: u64 = 0;
    if (0 as u64) < -(1 as i32) as u64
        && (if 1 != 0 { 0 as u64 } else { *x })
            .wrapping_sub(1 as i32 as u64)
            < 0 as i32 as u64
        && ((if 1 != 0 { 0 as i32 } else { scale_factor })
            - 1 as i32) < 0 as i32
        && (if scale_factor < 0 as i32 {
            if *x < 0 as i32 as u64 {
                if (if 1 != 0 {
                    0 as i32 as u64
                } else {
                    (-(1 as i32) as u64)
                        .wrapping_add(scale_factor as u64)
                })
                    .wrapping_sub(1 as i32 as u64)
                    < 0 as i32 as u64
                {
                    (*x
                        < (-(1 as i32) as u64)
                            .wrapping_div(scale_factor as u64)) as i32
                } else {
                    ((if (if (if ((if 1 != 0 {
                        0 as i32
                    } else {
                        scale_factor
                    }) - 1 as i32) < 0 as i32
                    {
                        !(((((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) + 1 as i32)
                            << (::core::mem::size_of::<i32>() as u64)
                                .wrapping_mul(8 as i32 as u64)
                                .wrapping_sub(2 as i32 as u64))
                            - 1 as i32) * 2 as i32 + 1 as i32)
                    } else {
                        (if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) + 0 as i32
                    }) < 0 as i32
                    {
                        (scale_factor
                            < -(if ((if 1 != 0 {
                                0 as i32
                            } else {
                                scale_factor
                            }) - 1 as i32) < 0 as i32
                            {
                                ((((if 1 != 0 {
                                    0 as i32
                                } else {
                                    scale_factor
                                }) + 1 as i32)
                                    << (::core::mem::size_of::<i32>() as u64)
                                        .wrapping_mul(8 as i32 as u64)
                                        .wrapping_sub(2 as i32 as u64))
                                    - 1 as i32) * 2 as i32 + 1 as i32
                            } else {
                                (if 1 != 0 {
                                    0 as i32
                                } else {
                                    scale_factor
                                }) - 1 as i32
                            })) as i32
                    } else {
                        ((0 as i32) < scale_factor) as i32
                    }) != 0
                    {
                        ((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) as u64)
                            .wrapping_add(-(1 as i32) as u64)
                            >> (::core::mem::size_of::<i32>() as u64)
                                .wrapping_mul(8 as i32 as u64)
                                .wrapping_sub(1 as i32 as u64)
                    } else {
                        (-(1 as i32) as u64)
                            .wrapping_div(-scale_factor as u64)
                    }) <= (-(1 as i32) as u64).wrapping_sub(*x))
                        as i32
                }
            } else {
                if (if (if (if 1 != 0 {
                    0 as i32 as u64
                } else {
                    ((if 1 != 0 {
                        0 as i32
                    } else {
                        scale_factor
                    }) as u64)
                        .wrapping_add(0 as i32 as u64)
                })
                    .wrapping_sub(1 as i32 as u64)
                    < 0 as i32 as u64
                {
                    !((if 1 != 0 {
                        0 as i32 as u64
                    } else {
                        ((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) as u64)
                            .wrapping_add(0 as i32 as u64)
                    })
                        .wrapping_add(1 as i32 as u64)
                        << (::core::mem::size_of::<u64>() as u64)
                            .wrapping_mul(8 as i32 as u64)
                            .wrapping_sub(2 as i32 as u64))
                        .wrapping_sub(1 as i32 as u64)
                        .wrapping_mul(2 as i32 as u64)
                        .wrapping_add(1 as i32 as u64)
                } else {
                    (if 1 != 0 {
                        0 as i32 as u64
                    } else {
                        ((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) as u64)
                            .wrapping_add(0 as i32 as u64)
                    })
                        .wrapping_add(0 as i32 as u64)
                }) < 0 as i32 as u64
                {
                    (((if 1 != 0 {
                        0 as i32
                    } else {
                        scale_factor
                    }) as u64)
                        .wrapping_add(0 as i32 as u64)
                        < (if (if 1 != 0 {
                            0 as i32 as u64
                        } else {
                            ((if 1 != 0 {
                                0 as i32
                            } else {
                                scale_factor
                            }) as u64)
                                .wrapping_add(0 as i32 as u64)
                        })
                            .wrapping_sub(1 as i32 as u64)
                            < 0 as i32 as u64
                        {
                            ((if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                ((if 1 != 0 {
                                    0 as i32
                                } else {
                                    scale_factor
                                }) as u64)
                                    .wrapping_add(0 as i32 as u64)
                            })
                                .wrapping_add(1 as i32 as u64)
                                << (::core::mem::size_of::<u64>()
                                    as u64)
                                    .wrapping_mul(8 as i32 as u64)
                                    .wrapping_sub(2 as i32 as u64))
                                .wrapping_sub(1 as i32 as u64)
                                .wrapping_mul(2 as i32 as u64)
                                .wrapping_add(1 as i32 as u64)
                        } else {
                            (if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                ((if 1 != 0 {
                                    0 as i32
                                } else {
                                    scale_factor
                                }) as u64)
                                    .wrapping_add(0 as i32 as u64)
                            })
                                .wrapping_sub(1 as i32 as u64)
                        })
                            .wrapping_neg()) as i32
                } else {
                    ((0 as i32 as u64)
                        < ((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) as u64)
                            .wrapping_add(0 as i32 as u64)) as i32
                }) != 0 && scale_factor == -(1 as i32)
                {
                    if (if 1 != 0 {
                        0 as i32 as u64
                    } else {
                        *x
                    })
                        .wrapping_sub(1 as i32 as u64)
                        < 0 as i32 as u64
                    {
                        ((0 as i32 as u64)
                            < (*x).wrapping_add(0 as i32 as u64))
                            as i32
                    } else {
                        ((0 as i32 as u64) < *x
                            && (-(1 as i32) as u64)
                                .wrapping_sub(0 as i32 as u64)
                                < (*x).wrapping_sub(1 as i32 as u64))
                            as i32
                    }
                } else {
                    ((0 as i32 as u64)
                        .wrapping_div(scale_factor as u64) < *x) as i32
                }
            }
        } else {
            if scale_factor == 0 as i32 {
                0 as i32
            } else {
                if *x < 0 as i32 as u64 {
                    if (if (if (if 1 != 0 {
                        0 as i32 as u64
                    } else {
                        (if 1 != 0 {
                            0 as i32 as u64
                        } else {
                            *x
                        })
                            .wrapping_add(0 as i32 as u64)
                    })
                        .wrapping_sub(1 as i32 as u64)
                        < 0 as i32 as u64
                    {
                        !((if 1 != 0 {
                            0 as i32 as u64
                        } else {
                            (if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                *x
                            })
                                .wrapping_add(0 as i32 as u64)
                        })
                            .wrapping_add(1 as i32 as u64)
                            << (::core::mem::size_of::<u64>() as u64)
                                .wrapping_mul(8 as i32 as u64)
                                .wrapping_sub(2 as i32 as u64))
                            .wrapping_sub(1 as i32 as u64)
                            .wrapping_mul(2 as i32 as u64)
                            .wrapping_add(1 as i32 as u64)
                    } else {
                        (if 1 != 0 {
                            0 as i32 as u64
                        } else {
                            (if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                *x
                            })
                                .wrapping_add(0 as i32 as u64)
                        })
                            .wrapping_add(0 as i32 as u64)
                    }) < 0 as i32 as u64
                    {
                        ((if 1 != 0 {
                            0 as i32 as u64
                        } else {
                            *x
                        })
                            .wrapping_add(0 as i32 as u64)
                            < (if (if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                (if 1 != 0 {
                                    0 as i32 as u64
                                } else {
                                    *x
                                })
                                    .wrapping_add(0 as i32 as u64)
                            })
                                .wrapping_sub(1 as i32 as u64)
                                < 0 as i32 as u64
                            {
                                ((if 1 != 0 {
                                    0 as i32 as u64
                                } else {
                                    (if 1 != 0 {
                                        0 as i32 as u64
                                    } else {
                                        *x
                                    })
                                        .wrapping_add(0 as i32 as u64)
                                })
                                    .wrapping_add(1 as i32 as u64)
                                    << (::core::mem::size_of::<u64>()
                                        as u64)
                                        .wrapping_mul(8 as i32 as u64)
                                        .wrapping_sub(2 as i32 as u64))
                                    .wrapping_sub(1 as i32 as u64)
                                    .wrapping_mul(2 as i32 as u64)
                                    .wrapping_add(1 as i32 as u64)
                            } else {
                                (if 1 != 0 {
                                    0 as i32 as u64
                                } else {
                                    (if 1 != 0 {
                                        0 as i32 as u64
                                    } else {
                                        *x
                                    })
                                        .wrapping_add(0 as i32 as u64)
                                })
                                    .wrapping_sub(1 as i32 as u64)
                            })
                                .wrapping_neg()) as i32
                    } else {
                        ((0 as i32 as u64)
                            < (if 1 != 0 {
                                0 as i32 as u64
                            } else {
                                *x
                            })
                                .wrapping_add(0 as i32 as u64)) as i32
                    }) != 0 && *x == -(1 as i32) as u64
                    {
                        if ((if 1 != 0 {
                            0 as i32
                        } else {
                            scale_factor
                        }) - 1 as i32) < 0 as i32
                        {
                            ((0 as i32 as u64)
                                < (scale_factor as u64)
                                    .wrapping_add(0 as i32 as u64)) as i32
                        } else {
                            ((-(1 as i32) as u64)
                                .wrapping_sub(0 as i32 as u64)
                                < (scale_factor - 1 as i32) as u64)
                                as i32
                        }
                    } else {
                        ((0 as i32 as u64).wrapping_div(*x)
                            < scale_factor as u64) as i32
                    }
                } else {
                    ((-(1 as i32) as u64)
                        .wrapping_div(scale_factor as u64) < *x) as i32
                }
            }
        }) != 0
    {
        let (fresh4, _fresh5) = (*x).overflowing_mul(scale_factor.try_into().unwrap());
        scaled = fresh4;
        if fresh4 > (u64::MAX / scale_factor as u64) {
            *x = if *x < 0 as i32 as u64 {
                !if (0 as i32 as u64) < -(1 as i32) as u64 {
                    -(1 as i32) as u64
                } else {
                    ((1 as i32 as u64)
                        << (::core::mem::size_of::<u64>() as u64)
                            .wrapping_mul(8 as i32 as u64)
                            .wrapping_sub(2 as i32 as u64))
                        .wrapping_sub(1 as i32 as u64)
                        .wrapping_mul(2 as i32 as u64)
                        .wrapping_add(1 as i32 as u64)
                }
            } else if (0 as i32 as u64) < -(1 as i32) as u64 {
                -(1 as i32) as u64
            } else {
                ((1 as i32 as u64)
                    << (::core::mem::size_of::<u64>() as u64)
                        .wrapping_mul(8 as i32 as u64)
                        .wrapping_sub(2 as i32 as u64))
                    .wrapping_sub(1 as i32 as u64)
                    .wrapping_mul(2 as i32 as u64)
                    .wrapping_add(1 as i32 as u64)
            };
            return LONGINT_OVERFLOW;
        }
    } else {
        let (fresh6, fresh7) = (*x).overflowing_mul(scale_factor.try_into().unwrap());
        scaled = fresh6;
        if fresh7 {
            *x = if *x < 0 as i32 as u64 {
                !if (0 as i32 as u64) < -(1 as i32) as u64 {
                    -(1 as i32) as u64
                } else {
                    ((1 as i32 as u64)
                        << (::core::mem::size_of::<u64>() as u64)
                            .wrapping_mul(8 as i32 as u64)
                            .wrapping_sub(2 as i32 as u64))
                        .wrapping_sub(1 as i32 as u64)
                        .wrapping_mul(2 as i32 as u64)
                        .wrapping_add(1 as i32 as u64)
                }
            } else if (0 as i32 as u64) < -(1 as i32) as u64 {
                -(1 as i32) as u64
            } else {
                ((1 as i32 as u64)
                    << (::core::mem::size_of::<u64>() as u64)
                        .wrapping_mul(8 as i32 as u64)
                        .wrapping_sub(2 as i32 as u64))
                    .wrapping_sub(1 as i32 as u64)
                    .wrapping_mul(2 as i32 as u64)
                    .wrapping_add(1 as i32 as u64)
            };
            return LONGINT_OVERFLOW;
        }
    }
    *x = scaled;
    LONGINT_OK
}
fn bkm_scale_by_power(x: &mut u64, base: i32, mut power: i32) -> strtol_error {
    let mut err: strtol_error = LONGINT_OK;
    loop {
        let fresh8 = power;
        power = power - 1;
        if !(fresh8 != 0) {
            break;
        }
        err = unsafe { ::core::mem::transmute::<u32, strtol_error>(err as u32 | bkm_scale(x, base) as u32) };
    }
    err
}
#[no_mangle]
pub fn xstrtoumax(
    s: *const libc::c_char,
    ptr: *mut *mut libc::c_char,
    strtol_base: i32,
    val: *mut u64,
    valid_suffixes: *const libc::c_char,
) -> strtol_error {
    let mut t_ptr: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut p: *mut *mut libc::c_char = 0 as *mut *mut libc::c_char;
    let mut tmp: u64 = 0;
    let mut err: strtol_error = LONGINT_OK;
    if 0 <= strtol_base && strtol_base <= 36 {} else {
        unsafe {
            __assert_fail(
                b"0 <= strtol_base && strtol_base <= 36\0" as *const u8
                    as *const libc::c_char,
                b"./include/xstrtol.c\0" as *const u8 as *const libc::c_char,
                86 as i32 as u32,
                (*::core::mem::transmute::<
                    &[u8; 79],
                    &[libc::c_char; 79],
                >(
                    b"strtol_error xstrtoumax(const char *, char **, int, uintmax_t *, const char *)\0",
                ))
                    .as_ptr(),
            );
        }
    }
    'c_2256: {
        if 0 <= strtol_base && strtol_base <= 36 {} else {
            unsafe {
                __assert_fail(
                    b"0 <= strtol_base && strtol_base <= 36\0" as *const u8
                        as *const libc::c_char,
                    b"./include/xstrtol.c\0" as *const u8 as *const libc::c_char,
                    86 as i32 as u32,
                    (*::core::mem::transmute::<
                        &[u8; 79],
                        &[libc::c_char; 79],
                    >(
                        b"strtol_error xstrtoumax(const char *, char **, int, uintmax_t *, const char *)\0",
                    ))
                        .as_ptr(),
                );
            }
        }
    };
    p = if !ptr.is_null() { ptr } else { &mut t_ptr };
    unsafe { *__errno_location() = 0 as i32 };
    if (0 as u64) < -(1 as i32) as u64 {
        let mut q: *const libc::c_char = s;
        let mut ch: libc::c_uchar = unsafe { *q as libc::c_uchar };
        while unsafe { *(*__ctype_b_loc()).offset(ch as i32 as isize) as i32
            & _ISspace as i32 as libc::c_ushort as i32 != 0 }
        {
            unsafe { q = q.offset(1) };
            ch = unsafe { *q as libc::c_uchar };
        }
        if ch as i32 == '-' as i32 {
            return LONGINT_INVALID;
        }
    }
    tmp = unsafe { strtoumax(s, p, strtol_base) };
    if unsafe { *p == s as *mut libc::c_char } {
        if !valid_suffixes.is_null() && unsafe { **p as i32 != 0 }
            && unsafe { !(strchr(valid_suffixes, **p as i32)).is_null() }
        {
            tmp = 1 as i32 as u64;
        } else {
            return LONGINT_INVALID
        }
    } else if unsafe { *__errno_location() != 0 as i32 } {
        if unsafe { *__errno_location() != 34 as i32 } {
            return LONGINT_INVALID;
        }
        err = LONGINT_OVERFLOW;
    }
    if valid_suffixes.is_null() {
        unsafe { *val = tmp };
        return err;
    }
    if unsafe { **p as i32 != '\0' as i32 } {
        let mut base: i32 = 1024 as i32;
        let mut suffixes: i32 = 1 as i32;
        let mut overflow: strtol_error = LONGINT_OK;
        if unsafe { (strchr(valid_suffixes, **p as i32)).is_null() } {
            unsafe { *val = tmp };
            return unsafe { ::core::mem::transmute::<u32, strtol_error>((err as u32 | LONGINT_INVALID_SUFFIX_CHAR as i32 as u32) as u32) };
        }
        match unsafe { **p as i32 } {
            69 | 71 | 103 | 107 | 75 | 77 | 109 | 80 | 81 | 82 | 84 | 116 | 89 | 90 => {
                if unsafe { !(strchr(valid_suffixes, '0' as i32)).is_null() } {
                    match unsafe { *(*p.offset(0 as i32 as isize))
                        .offset(1 as i32 as isize) as i32 }
                    {
                        105 => {
                            if unsafe { *(*p.offset(0 as i32 as isize))
                                .offset(2 as i32 as isize) as i32
                                == 'B' as i32 }
                            {
                                suffixes += 2 as i32;
                            }
                        }
                        66 | 68 => {
                            base = 1000 as i32;
                            suffixes += 1;
                            suffixes;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let tmp_ref = unsafe { &mut *val };
        match unsafe { **p as i32 } {
            98 => {
                overflow = bkm_scale(&mut tmp, 512 as i32);
            }
            66 => {
                overflow = bkm_scale(&mut tmp, 1024 as i32);
            }
            99 => {
                overflow = LONGINT_OK;
            }
            69 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 6 as i32);
            }
            71 | 103 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 3 as i32);
            }
            107 | 75 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 1 as i32);
            }
            77 | 109 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 2 as i32);
            }
            80 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 5 as i32);
            }
            81 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 10 as i32);
            }
            82 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 9 as i32);
            }
            84 | 116 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 4 as i32);
            }
            119 => {
                overflow = bkm_scale(&mut tmp, 2 as i32);
            }
            89 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 8 as i32);
            }
            90 => {
                overflow = bkm_scale_by_power(&mut tmp, base, 7 as i32);
            }
            _ => {
                unsafe { *val = tmp };
                return unsafe { ::core::mem::transmute::<u32, strtol_error>((err as u32 | LONGINT_INVALID_SUFFIX_CHAR as i32 as u32) as u32) };
            }
        }
        err = unsafe { ::core::mem::transmute::<u32, strtol_error>(err as u32 | overflow as u32) };
        unsafe { *p = (*p).offset(suffixes as isize) };
        if unsafe { **p != 0 } {
            err = unsafe { ::core::mem::transmute::<u32, strtol_error>(
                err as u32
                    | LONGINT_INVALID_SUFFIX_CHAR as i32 as u32,
            ) };
        }
    }
    unsafe { *val = tmp };
    return err;
}
