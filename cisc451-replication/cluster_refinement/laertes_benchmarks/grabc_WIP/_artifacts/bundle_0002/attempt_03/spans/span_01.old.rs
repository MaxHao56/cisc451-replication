unsafe extern "C" fn MXError(mut display: *mut Display,
                             mut error: *mut XErrorEvent) -> std::os::raw::c_int {
    let mut xerrcode: std::os::raw::c_int = 0;
    xerrcode = (*error).error_code as std::os::raw::c_int;
    if xerrcode == 11 as std::os::raw::c_int ||
           xerrcode == 10 as std::os::raw::c_int &&
               (*error).request_code as std::os::raw::c_int == 88 as std::os::raw::c_int {
        return 0 as std::os::raw::c_int
    } else {
        match (*error).request_code as std::os::raw::c_int {
            14 => {
                if (*error).error_code as std::os::raw::c_int == 9 as std::os::raw::c_int {
                    return 0 as std::os::raw::c_int
                }
            }
            3 | 15 => {
                if (*error).error_code as std::os::raw::c_int == 3 as std::os::raw::c_int {
                    return 0 as std::os::raw::c_int
                }
            }
            91 => {
                if (*error).error_code as std::os::raw::c_int == 2 as std::os::raw::c_int {
                    return 0 as std::os::raw::c_int
                }
            }
            _ => { }
        }
    }
    return 1 as std::os::raw::c_int;
}