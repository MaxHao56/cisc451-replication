pub fn rotl_sz(x: usize, n: i32) -> usize {
    x.rotate_left(n as u32)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr32(x: u32, n: i32) -> u32 {
 