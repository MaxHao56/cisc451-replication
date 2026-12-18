use ::libc;
extern "C" {
    fn malloc(_: libc::c_ulong) -> *mut libc::c_void;
    fn memcpy(
        _: *mut libc::c_void,
        _: *const libc::c_void,
        _: libc::c_ulong,
    ) -> *mut libc::c_void;
    fn last_component(filename: *const libc::c_char) -> *mut libc::c_char;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
fn dir_len(file: *const libc::c_char) -> size_t {
    unsafe {
        let mut prefix_length: size_t = 0;
        let mut length: size_t = 0;

        prefix_length = prefix_length.wrapping_add(
            if prefix_length != 0 {
                (0 != 0 && *file.offset(prefix_length as isize) as i32 == '/' as i32) as i32 as u64
            } else if *file.offset(0 as isize) as i32 == '/' as i32 {
                if 0 != 0
                    && *file.offset(1 as isize) as i32 == '/' as i32
                    && !(*file.offset(2 as isize) as i32 == '/' as i32)
                {
                    2
                } else {
                    1
                }
            } else {
                0
            } as u64,
        );

        length = (last_component(file)).offset_from(file) as libc::c_long as size_t;

        while prefix_length < length {
            if !(*file
                .offset(length.wrapping_sub(1) as isize) as i32 == '/' as i32)
            {
                break;
            }
            length = length.wrapping_sub(1);
        }
        length
    }
}
#[no_mangle]
fn mdir_name(file: *const libc::c_char) -> *mut libc::c_char {
    unsafe {
        let length: size_t = dir_len(file);
        let append_dot: bool = length == 0
            || 0 != 0 && length == 0
                && *file.offset(2 as isize) as i32 != '\0' as i32
                && !(*file.offset(2 as isize) as i32 == '/' as i32);

        let dir: *mut libc::c_char = malloc(
            length
                .wrapping_add(append_dot as u64)
                .wrapping_add(1),
        ) as *mut libc::c_char;

        if dir.is_null() {
            return 0 as *mut libc::c_char;
        }

        memcpy(dir as *mut libc::c_void, file as *const libc::c_void, length);

        if append_dot {
            *dir.offset(length as isize) = '.' as i32 as libc::c_char;
        }
        *dir.offset(length.wrapping_add(append_dot as u64) as isize) = '\0' as i32 as libc::c_char;
        dir
    }
}
