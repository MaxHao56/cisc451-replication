pub unsafe extern "C" fn dir_len(file: *const libc::c_char) -> size_t {
    let mut prefix_length: size_t = 0;
    let mut length: size_t = 0;

    prefix_length = prefix_length.wrapping_add(
        if prefix_length != 0 {
            if *file.offset(prefix_length as isize) as libc::c_int == '/' as i32 {
                1
            } else {
                0
            }
        } else if *file.offset(0 as libc::c_int as isize) as libc::c_int == '/' as i32 {
            if *file.offset(1 as libc::c_int as isize) as libc::c_int == '/' as i32
                && !(*file.offset(2 as libc::c_int as isize) as libc::c_int == '/' as i32)
            {
                2
            } else {
                1
            }
        } else {
            0
        }
    );

    length = (last_component(file)).offset_from(file) as libc::c_long as size_t;

    while prefix_length < length {
        if *file.offset(length.wrapping_sub(1) as isize) as libc::c_int != '/' as i32 {
            break;
        }
        length = length.wrapping_sub(1);
    }

    return length;
}
#[no_mangle]
pub unsafe extern "C" fn mdir_name(file: *const libc::c_char) -> *mut libc::c_char {
    let mut length: size_t = dir_len(file);
 