
use ::libc;
extern "C" {
    fn toupper(_: libc::c_int) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn memcasecmp(vs1: &[u8], vs2: &[u8], n: usize) -> i32 {
    let len1 = vs1.len();
    let len2 = vs2.len();
    let len = n.min(len1).min(len2);

    for i in 0..len {
        let u1 = vs1[i];
        let u2 = vs2[i];

        let u1_upper = unsafe { toupper(u1 as i32) };
        let u2_upper = unsafe { toupper(u2 as i32) };

        let diff = if i32::MAX / 2 > 127 {
            u1_upper - u2_upper
        } else {
            (u1_upper > u2_upper) as i32 - (u1_upper < u2_upper) as i32
        };

        if diff != 0 {
            return diff;
        }
    }

    0
}

