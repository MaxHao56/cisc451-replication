fn mbszero(ps: &mut mbstate_t) {
    unsafe {
        std::ptr::write_bytes(ps, 0, std::mem::size_of::<mbstate_t>());
    }
}
#[no_mangle]
p