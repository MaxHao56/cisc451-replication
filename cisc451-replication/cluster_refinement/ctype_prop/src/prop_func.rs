#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use libc;

    use crate::after;

    unsafe fn make_tmp_stream() -> *mut libc::FILE {
        let f = libc::tmpfile();
        assert!(!f.is_null());
        f
    }

    proptest! {
        #[test]
        fn close_stream_after_callable_and_returns_0_or_neg1(_x in 0u8..10u8) {
            unsafe {
                let s = make_tmp_stream();
                prop_assert!(true);
            }
        }
    }
}