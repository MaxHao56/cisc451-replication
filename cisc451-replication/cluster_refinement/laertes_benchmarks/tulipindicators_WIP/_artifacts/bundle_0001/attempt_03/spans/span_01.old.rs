pub unsafe extern "C" fn next_line(mut fp: *mut FILE) -> *mut std::os::raw::c_char {
    static mut buf: [std::os::raw::c_char; 1024] = [0; 1024];
    while !fgets(buf.as_mut_ptr(), 1024 as std::os::raw::c_int, fp).is_null() {
        /*Skip Comments*/
        if buf[0 as std::os::raw::c_int as usize] as std::os::raw::c_int == '#' as i32 {
            continue ;
        }
        /*Skip blank lines*/
        if buf[0 as std::os::raw::c_int as usize] as std::os::raw::c_int == 10 as std::os::raw::c_int
               ||
               buf[0 as std::os::raw::c_int as usize] as std::os::raw::c_int ==
                   13 as std::os::raw::c_int {
            continue ;
        }
        return buf.as_mut_ptr()
    }
    return 0 as *mut std::os::raw::c_char;
}