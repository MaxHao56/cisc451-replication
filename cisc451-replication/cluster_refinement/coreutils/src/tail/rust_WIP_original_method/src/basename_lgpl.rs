
use ::libc;
extern "C" {
    fn strlen(_: *const libc::c_char) -> libc::c_ulong;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub unsafe extern "C" fn last_component(
    mut name: *const libc::c_char,
) -> *mut libc::c_char {
    let mut base: *const libc::c_char = name.offset(0 as libc::c_int as isize);
    let mut p: *const libc::c_char = 0 as *const libc::c_char;
    let mut last_was_slash: bool = 0 as libc::c_int != 0;
    while *base as libc::c_int == '/' as i32 {
        base = base.offset(1);
        base;
    }
    p = base;
    while *p != 0 {
        if *p as libc::c_int == '/' as i32 {
            last_was_slash = 1 as libc::c_int != 0;
        } else if last_was_slash {
            base = p;
            last_was_slash = 0 as libc::c_int != 0;
        }
        p = p.offset(1);
        p;
    }
    return base as *mut libc::c_char;
}
#[no_mangle]
pub fn base_len(name: *const libc::c_char) -> usize {
    unsafe {
        let name_str = std::ffi::CStr::from_ptr(name);
        let name_bytes = name_str.to_bytes();
        let mut len = name_bytes.len();

        while len > 1 && name_bytes[len - 1] == b'/' {
            len -= 1;
        }

        len
    }
}

