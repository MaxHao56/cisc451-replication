unsafe extern "C" fn mbszero(mut ps: *mut mbstate_t) {
    ps.write_bytes(0, 1);
}
#[no_mangle]
pub static mut quoting_style_args: [*const libc::c_char; 11] = [
    b"literal\0" as *const u8 as *const libc::c_char,
 