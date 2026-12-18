unsafe extern "C" fn rotr_sz(x: usize, n: libc::c_int) -> usize {
    (x as u64).rotate_right(n as u32) as usize
}
static mut default_tuning: Hash_tuning = {
    let mut init = hash_tuning {
        shrink_threshold: 0.0f32,
        shrink_factor: 1.0f32,
 