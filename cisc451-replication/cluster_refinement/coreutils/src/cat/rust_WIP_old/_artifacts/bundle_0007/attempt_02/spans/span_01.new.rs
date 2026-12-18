pub fn xcharalloc(n: usize) -> *mut libc::c_char {
    if std::mem::size_of::<libc::c_char>() == 1 {
        unsafe { xmalloc(n.try_into().unwrap()) as *mut libc::c_char }
    } else {
        unsafe { xnmalloc(n.try_into().unwrap(), std::mem::size_of::<libc::c_char>().try_into().unwrap()) as *mut libc::c_char }
    }
}
#[no_mangle]
p