unsafe extern "C" fn mbszero(mut ps: *mut mbstate_t) {
    ps.write_bytes(0, 1);
}
static mut internal_state: mbstate_t = mbstate_t {
    __count: 0,
    __value: C2RustUnnamed { __wch: 0 },
}