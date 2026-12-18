unsafe extern "C" fn next_prime(mut candidate: usize) -> usize {
    if candidate < 10 {
        candidate = 10;
    }
    candidate |= 1;
    while usize::MAX != candidate && !is_prime(candidate as size_t) {
        candidate = candidate.wrapping_add(2);
    }
    candidate
}
#