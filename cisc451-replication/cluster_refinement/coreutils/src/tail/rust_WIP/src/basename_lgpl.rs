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

        while *base as libc::c_int == '/' as i32 {
            base = base.offset(1);
        }

        p = base;

        while !p.is_null() && *p != 0 {
            if *p as libc::c_int == '/' as i32 {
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
pub fn base_len(name: *const libc::c_char) -> usize {
    let len = unsafe { strlen(name) };
    let mut len = len;
    while 1 < len
        && unsafe { *name.offset(len.wrapping_sub(1) as isize) as i32 == '/' as i32 }
    {
        len = len.wrapping_sub(1);
    }

    if false && len == 1
        && unsafe { *name.offset(0) as i32 == '/' as i32 }
        && unsafe { *name.offset(1) as i32 == '/' as i32 }
        && unsafe { *name.offset(2) == 0 }
    {
        return 2;
    }

    if false && false && len == 0
        && unsafe { *name.offset(0) as i32 == '/' as i32 }
    {
        return 1;
    }
    len.try_into().unwrap()
}
