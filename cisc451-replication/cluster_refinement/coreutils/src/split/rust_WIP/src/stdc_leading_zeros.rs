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
fn __gl_stdbit_clzl(n: u64) -> i32 {
    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * core::mem::size_of::<u64>()) as i32
    }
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
pub fn stdc_leading_zeros_ui(n: u32) -> u32 {
    unsafe { __gl_stdbit_clz(n) as u32 }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_uc(n: u8) -> u32 {
    (stdc_leading_zeros_ui(n as u32) as u64)
        .wrapping_sub(
            (8 as u64)
                .wrapping_mul(
                    (core::mem::size_of::<u32>() as u64)
                        .wrapping_sub(
                            core::mem::size_of::<u8>() as u64,
                        ),
                ),
        ) as u32
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_us(n: u16) -> u32 {
    (stdc_leading_zeros_ui(n as u32) as u64)
        .wrapping_sub(
            (8 as u64)
                .wrapping_mul(
                    (core::mem::size_of::<u32>() as u64)
                        .wrapping_sub(
                            core::mem::size_of::<u16>() as u64,
                        ),
                ),
        ) as u32
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_ul(n: u64) -> u32 {
    __gl_stdbit_clzl(n) as u32
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn stdc_leading_zeros_ull(n: u64) -> u32 {
    __gl_stdbit_clzll(n) as u32
}
