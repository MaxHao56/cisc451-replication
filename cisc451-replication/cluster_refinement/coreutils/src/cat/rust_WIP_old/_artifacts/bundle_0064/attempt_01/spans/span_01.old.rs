pub unsafe extern "C" fn stdc_leading_zeros_uc(mut n: libc::c_uchar) -> libc::c_uint {
    return (stdc_leading_zeros_ui(n as libc::c_uint) as libc::c_ulong)
        .wrapping_sub(
            (8 as libc::c_int as libc::c_ulong)
                .wrapping_mul(
                    (::core::mem::size_of::<libc::c_uint>() as libc::c_ulong)
                        .wrapping_sub(
                            ::core::mem::size_of::<libc::c_uchar>() as libc::c_ulong,
                        ),
                ),
        ) as libc::c_uint;
}