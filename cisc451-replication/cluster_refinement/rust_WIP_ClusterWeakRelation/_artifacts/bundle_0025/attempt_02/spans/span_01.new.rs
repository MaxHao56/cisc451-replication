pub fn stdc_leading_zeros_uc(n: libc::c_uchar) -> libc::c_uint {
    unsafe {
        (stdc_leading_zeros_ui(n as libc::c_uint) as libc::c_ulong)
            .wrapping_sub(
                (8 as libc::c_ulong)
                    .wrapping_mul(
                        (core::mem::size_of::<libc::c_uint>() as libc::c_ulong)
                            .wrapping_sub(
                                core::mem::size_of::<libc::c_uchar>() as libc::c_ulong,
                            ),
                    ),
 