pub fn timespectod(a: timespec) -> f64 {
    a.tv_sec as f64 + a.tv_nsec as f64 / 1e9
}