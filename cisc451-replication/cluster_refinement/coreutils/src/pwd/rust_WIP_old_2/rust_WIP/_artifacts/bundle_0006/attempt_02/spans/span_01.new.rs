pub unsafe extern "C" fn xcharalloc(mut n: size_t) -> *mut libc::c_char {
    if core::mem::size_of::<libc::c_char>() as libc::c_ulong == 1 {
        xmalloc(n) as *mut libc::c_char
    } else {
        xnmalloc(n, core::mem::size_of::<libc::c_char>() as libc::c_ulong) as *mut libc::c_char
    }
}
#[no_mangle]
p