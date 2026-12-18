use ::libc;
pub type __uintmax_t = libc::c_ulong;
pub type uintmax_t = __uintmax_t;
#[no_mangle]
pub fn umaxtostr(i: u128, buf: &mut [u8]) -> &mut [u8] {
    let mut p = buf.len();
    buf[p - 1] = 0;
    let mut i = i;
    if i < 0 {
        loop {
            p -= 1;
            buf[p - 1] = (b'0' - (i % 10) as u8) as u8;
            i /= 10;
            if i == 0 {
                break;
            }
        }
        p -= 1;
        buf[p - 1] = b'-';
    } else {
        loop {
            p -= 1;
            buf[p - 1] = (b'0' + (i % 10) as u8) as u8;
            i /= 10;
            if i == 0 {
                break;
            }
        }
    }
    &mut buf[p - 1..]
}
