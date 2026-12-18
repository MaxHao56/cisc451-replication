use ::libc;
extern "C" {
    fn strlen(_: *const libc::c_char) -> libc::c_ulong;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
fn last_component(name: *const libc::c_char) -> *mut libc::c_char {
    unsafe {
        let mut base: *const libc::c_char = name.offset(0);
        let mut p: *const libc::c_char = std::ptr::null();
        let mut last_was_slash: bool = false;

        while *base as i32 == '/' as i32 {
            base = base.offset(1);
        }

        p = base;

        while *p != 0 {
            if *p as i32 == '/' as i32 {
                last_was_slash = true;
            } else if last_was_slash {
                base = p;
                last_was_slash = false;
            }
            p = p.offset(1);
        }

        base as *mut libc::c_char
    }
}
#[no_mangle]
fn base_len(name: *const libc::c_char) -> size_t {
    unsafe {
        let mut len: size_t = 0;
        let mut prefix_len: size_t = 0;
        len = strlen(name);

        while (1 as libc::c_int as libc::c_ulong) < len
            && *name.offset(len.wrapping_sub(1) as isize) as i32 == '/' as i32
        {
            len = len.wrapping_sub(1);
        }

        if false && len == 1 && *name.offset(0) as i32 == '/' as i32
            && *name.offset(1) as i32 == '/' as i32
            && *name.offset(2) == 0
        {
            return 2;
        }

        if false && prefix_len != 0 && len == prefix_len
            && *name.offset(prefix_len as isize) as i32 == '/' as i32
        {
            return prefix_len.wrapping_add(1);
        }

        len
    }
}
