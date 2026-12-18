




use ::libc;
#[inline]
unsafe extern "C" fn __gl_stdbit_clz(mut n: libc::c_uint) -> libc::c_int {
    return (if n != 0 {
        n.leading_zeros() as i32 as libc::c_ulong
    } else {
        (8 as libc::c_int as libc::c_ulong)
            .wrapping_mul(::core::mem::size_of::<libc::c_uint>() as libc::c_ulong)
    }) as libc::c_int;
}
#[inline]
unsafe extern "C" fn __gl_stdbit_clzl(mut n: libc::c_ulong) -> libc::c_int {
    return (if n != 0 {
        n.leading_zeros() as i32 as libc::c_ulong
    } else {
        (8 as libc::c_int as libc::c_ulong)
            .wrapping_mul(::core::mem::size_of::<libc::c_ulong>() as libc::c_ulong)
    }) as libc::c_int;
}
#[inline]
fn __gl_stdbit_clzll(n: u64) -> i32 {
    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * std::mem::size_of::<u64>()) as i32
    }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn stdc_leading_zeros_ui(mut n: libc::c_uint) -> libc::c_uint {
    return __gl_stdbit_clz(n) as libc::c_uint;
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_uc(n: u8) -> u32 {
    let n_u32 = n as u32;
    let leading_zeros = unsafe { stdc_leading_zeros_ui(n_u32) as u64 };
    let size_diff = (std::mem::size_of::<u32>() - std::mem::size_of::<u8>()) as u64;
    let adjustment = 8 * size_diff;
    (leading_zeros.wrapping_sub(adjustment)) as u32
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_us(n: u16) -> u32 {
    unsafe {
        (stdc_leading_zeros_ui(n as u32) as u64)
            .wrapping_sub(
                (8u64).wrapping_mul(
                    (std::mem::size_of::<u32>() as u64)
                        .wrapping_sub(std::mem::size_of::<u16>() as u64),
                ),
            ) as u32
    }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_ul(n: u64) -> u32 {
    n.leading_zeros()
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_ull(n: u64) -> u32 {
    n.leading_zeros()
}

