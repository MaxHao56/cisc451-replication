pub fn rotl64(x: u64, n: i32) -> u64 {
    (x << n | x >> (64 - n)) & 0xffffffffffffffff
}