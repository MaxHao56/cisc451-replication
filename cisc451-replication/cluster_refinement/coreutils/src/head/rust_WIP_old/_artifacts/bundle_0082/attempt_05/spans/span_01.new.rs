pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let c_args: Vec<std::ffi::CString> = args
        .iter()
        .map(|arg| std::ffi::CString::new(arg.as_str()).expect("Failed to convert argument into CString."))
        .collect();
    let arg_ptrs: Vec<*mut libc::c_char> = c_args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();

    let exit_code = unsafe {
        main_0(
            c_args.len() as libc::c_int,
            arg_ptrs.as_ptr() as *mut *mut libc::c_char,
        )
    };
    std::process::exit(exit_code as i32);
}