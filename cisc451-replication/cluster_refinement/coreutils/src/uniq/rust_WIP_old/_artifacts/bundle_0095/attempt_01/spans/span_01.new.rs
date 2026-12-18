pub fn main() {
    let args: Vec<CString> = std::env::args()
        .map(|arg| CString::new(arg).expect("Failed to convert argument into CString."))
        .collect();

    let c_args: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();

    let return_code = unsafe {
        main_0(
            c_args.len() as libc::c_int,
            c_args.as_ptr() as *mut *mut libc::c_char,
        ) as i32
    };

    std::process::exit(return_code);
}