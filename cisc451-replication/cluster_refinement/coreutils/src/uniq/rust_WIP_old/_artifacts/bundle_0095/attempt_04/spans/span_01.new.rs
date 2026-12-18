pub fn main() {
    let args: Vec<std::ffi::CString> = std::env::args()
        .map(|arg| std::ffi::CString::new(arg).expect("Failed to convert argument into CString."))
        .collect();

    let mut c_args: Vec<*mut libc::c_char> = args
        .into_iter()
        .map(|arg| arg.into_raw())
        .collect();

    c_args.push(std::ptr::null_mut());

    let return_code = unsafe {
        main_0(
            (c_args.len() - 1) as libc::c_int,
            c_args.as_mut_ptr() as *mut *mut libc::c_char,
        ) as i32
    };

