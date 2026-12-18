pub fn __gl_stdbit_ctz(n: u32) -> i32 {
    if n != 0 {
        n.trailing_zeros() as i32
    } else {
        (8 * std::mem::size_of::<u32>()) as i32
    }
}
#