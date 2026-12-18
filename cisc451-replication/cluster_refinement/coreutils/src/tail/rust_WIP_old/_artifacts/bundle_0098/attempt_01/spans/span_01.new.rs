pub fn rotr_sz(x: usize, n: i32) -> usize {
    x.rotate_right(n as u32)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl_sz(x: usize, n: i32) -> usize {
 