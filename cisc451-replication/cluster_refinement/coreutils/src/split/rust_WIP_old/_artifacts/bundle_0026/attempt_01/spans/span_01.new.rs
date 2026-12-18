pub unsafe extern "C" fn stdc_leading_zeros_us(n: libc::c_ushort) -> libc::c_uint {
    (stdc_leading_zeros_ui(n as libc::c_uint) as libc::c_ulong)
        .wrapping_sub(
            (8 as libc::c_int as libc::c_ulong)
                .wrapping_mul(
                    (core::mem::size_of::<libc::c_uint>() as libc::c_ulong)
                        .wrapping_sub(
                            core::mem::size_of::<libc::c_ushort>() as libc::c_ulong,
                        ),
                ),
        ) as libc::c_uint
}