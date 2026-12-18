#![allow(non_camel_case_types, unused_mut, clippy::missing_safety_doc)]
pub type idx_t = libc::c_long;

pub unsafe extern "C" fn clamp_add(mut a: libc::c_int, mut b: libc::c_int) -> libc::c_int {
    let s = (a as i64) + (b as i64);
    return saturate(s);
}

pub unsafe extern "C" fn saturate(mut s: i64) -> libc::c_int {
    if s > i32::MAX as i64 { return i32::MAX; }
    if s < i32::MIN as i64 { return i32::MIN; }
    return s as libc::c_int;
}

pub unsafe extern "C" fn double_in_place(mut p: *mut libc::c_int) {
    *p = (*p).wrapping_mul(2);
}

pub unsafe extern "C" fn width(mut n: idx_t) -> idx_t {
    let mut w: idx_t = 1;
    let mut x = n;
    while x / 10 != 0 { x /= 10; w += 1; }
    return w;
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds() { unsafe { assert_eq!(super::clamp_add(2, 3), 5); } }
}
