unsafe extern "C" fn uInt64_to_double(mut n: *mut UInt64) -> std::os::raw::c_double {
    let mut i: Int32 = 0;
    let mut base: std::os::raw::c_double = 1.0f64;
    let mut sum: std::os::raw::c_double = 0.0f64;
    i = 0 as std::os::raw::c_int;
    while i < 8 as std::os::raw::c_int {
        sum += base * (*n).b[i as usize] as std::os::raw::c_double;
        base *= 256.0f64;
        i += 1
    }
    return sum;
}