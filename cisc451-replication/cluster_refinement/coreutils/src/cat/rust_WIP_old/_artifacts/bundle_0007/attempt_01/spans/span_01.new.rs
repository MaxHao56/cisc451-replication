pub fn xcharalloc(n: usize) -> *mut libc::c_char {
    if std::mem::size_of::<libc::c_char>() == 1 {
        xmalloc(n) as *mut libc::c_char
    } else {
        xnmalloc(n, std::mem::size_of::<libc::c_char>()) as *mut libc::c_char
    }
}
#[no_mangle]
p