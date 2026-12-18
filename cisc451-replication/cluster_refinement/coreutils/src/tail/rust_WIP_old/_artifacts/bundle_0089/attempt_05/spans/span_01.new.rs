unsafe extern "C" fn is_prime(candidate: usize) -> bool {
    if candidate <= 1 {
        return false;
    }
    if candidate <= 3 {
        return true;
    }
    if candidate % 2 == 0 {
        return false;
    }

    let mut divisor: usize = 3;
    while divisor.wrapping_mul(divisor) <= candidate {
        if candidate % divisor == 0 {
            return false;
        }
        divisor += 2;
 