pub fn initbuffer(linebuffer: *mut linebuffer) {
    unsafe {
        linebuffer.write_bytes(0, 1);
    }
}
#[no_mangle]
p