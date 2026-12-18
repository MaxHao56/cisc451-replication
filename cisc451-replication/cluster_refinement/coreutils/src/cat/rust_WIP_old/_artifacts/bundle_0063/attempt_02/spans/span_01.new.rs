pub fn stdc_leading_zeros_us(n: u16) -> u32 {
    unsafe {
        (stdc_leading_zeros_ui(n as u32) as u64)
            .wrapping_sub(
                (8u64).wrapping_mul(
                    (core::mem::size_of::<u32>() as u64)
                        .wrapping_sub(core::mem::size_of::<u16>() as u64),
                ),
            ) as u32
    }
}
#