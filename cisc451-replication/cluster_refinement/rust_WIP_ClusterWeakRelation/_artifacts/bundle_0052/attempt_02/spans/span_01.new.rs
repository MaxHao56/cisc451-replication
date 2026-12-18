pub unsafe extern "C" fn last_component(
    name: *const libc::c_char,
) -> *mut libc::c_char {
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

 