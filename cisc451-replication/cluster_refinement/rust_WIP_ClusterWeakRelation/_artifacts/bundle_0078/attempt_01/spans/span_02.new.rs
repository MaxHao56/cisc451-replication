    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * ::core::mem::size_of::<libc::c_ulonglong>()) as libc::c_int
    }
}
#[no_mangle]
#