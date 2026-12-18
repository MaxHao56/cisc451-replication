use ::libc;
pub type __off_t = libc::c_long;
pub type off_t = __off_t;
#[no_mangle]
pub fn offtostr(i: off_t, buf: *mut i8) -> *mut i8 {
    unsafe {
        let mut p = buf.offset({
            let size_of_off_t = core::mem::size_of::<off_t>() as u64;
            let term1 = size_of_off_t.wrapping_mul(8);
            let term2 = if (0 as off_t) < -(1 as i32) as off_t { 1 } else { 0 } as u64;
            let term3 = term1.wrapping_sub(term2);
            let term4 = term3.wrapping_mul(146);
            let term5 = term4.wrapping_add(484);
            let term6 = term5.wrapping_div(485);
            let term7 = term6.wrapping_add(if (0 as off_t) < -(1 as i32) as off_t { 1 } else { 0 } as u64);
            term7 as isize
        });

        *p = 0;

        let mut mut_i = i;
        if mut_i < 0 {
            loop {
                p = p.offset(-1);
                *p = ('0' as i32 as i64 - mut_i % 10) as i8;
                mut_i /= 10;
                if mut_i == 0 {
                    break;
                }
            }
            p = p.offset(-1);
            *p = '-' as i8;
        } else {
            loop {
                p = p.offset(-1);
                *p = ('0' as i32 as i64 + mut_i % 10) as i8;
                mut_i /= 10;
                if mut_i == 0 {
                    break;
                }
            }
        }
        p
    }
}
