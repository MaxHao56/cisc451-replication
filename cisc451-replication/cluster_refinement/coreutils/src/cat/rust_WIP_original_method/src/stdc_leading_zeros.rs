





use ::libc;
#[inline]
fn __gl_stdbit_clz(n: u32) -> i32 {
    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * std::mem::size_of::<u32>()) as i32
    }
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
unsafe extern "C" fn __gl_stdbit_clzll(mut n: libc::c_ulonglong) -> libc::c_int {
    return (if n != 0 {
        n.leading_zeros() as i32 as libc::c_ulong
    } else {
        (8 as libc::c_int as libc::c_ulong)
            .wrapping_mul(::core::mem::size_of::<libc::c_ulonglong>() as libc::c_ulong)
    }) as libc::c_int;
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_ui(n: u32) -> u32 {
    n.leading_zeros()
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_uc(n: u8) -> u32 {
    let n_u32 = n as u32;
    let leading_zeros = stdc_leading_zeros_ui(n_u32) as u64;
    let size_diff = (std::mem::size_of::<u32>() - std::mem::size_of::<u8>()) as u64;
    let result = leading_zeros.wrapping_sub(8 * size_diff);
    result as u32
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_us(n: u16) -> u32 {
    (stdc_leading_zeros_ui(n as u32) as u64)
        .wrapping_sub(
            (8u64).wrapping_mul(
                (std::mem::size_of::<u32>() as u64)
                    .wrapping_sub(std::mem::size_of::<u16>() as u64),
            ),
        ) as u32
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

