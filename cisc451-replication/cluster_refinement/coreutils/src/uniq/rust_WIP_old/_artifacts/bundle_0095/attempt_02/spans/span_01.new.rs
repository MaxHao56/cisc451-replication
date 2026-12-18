pub fn main() {
    let args: Vec<CString> = std::env::args()
        .map(|arg| CString::new(arg).expect("Failed to convert argument into CString."))
        .collect();

    let mut c_args: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();

    c_args.push(std::ptr::null_mut());

    let return_code = unsafe {
        main_0(
            (c_args.len() - 1) as libc::c_int,
            c_args.as_mut_ptr() as *mut *mut libc::c_char,
        ) as i32
    };

