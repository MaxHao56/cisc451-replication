use ::libc;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    static mut program_invocation_name: *mut libc::c_char;
    static mut program_invocation_short_name: *mut libc::c_char;
    static mut stderr: *mut FILE;
    fn fputs(__s: *const libc::c_char, __stream: *mut FILE) -> libc::c_int;
    fn abort() -> !;
    fn strncmp(
        _: *const libc::c_char,
        _: *const libc::c_char,
        _: libc::c_ulong,
    ) -> libc::c_int;
    fn strrchr(_: *const libc::c_char, _: libc::c_int) -> *mut libc::c_char;
}
pub type FILE = _IO_FILE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: libc::c_int,
    pub _IO_read_ptr: *mut libc::c_char,
    pub _IO_read_end: *mut libc::c_char,
    pub _IO_read_base: *mut libc::c_char,
    pub _IO_write_base: *mut libc::c_char,
    pub _IO_write_ptr: *mut libc::c_char,
    pub _IO_write_end: *mut libc::c_char,
    pub _IO_buf_base: *mut libc::c_char,
    pub _IO_buf_end: *mut libc::c_char,
    pub _IO_save_base: *mut libc::c_char,
    pub _IO_backup_base: *mut libc::c_char,
    pub _IO_save_end: *mut libc::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: libc::c_int,
    pub _flags2: libc::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: libc::c_ushort,
    pub _vtable_offset: libc::c_schar,
    pub _shortbuf: [libc::c_char; 1],
    pub _lock: *mut libc::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut libc::c_void,
    pub __pad5: size_t,
    pub _mode: libc::c_int,
    pub _unused2: [libc::c_char; 20],
}
pub type size_t = libc::c_ulong;
pub type __off64_t = libc::c_long;
pub type _IO_lock_t = ();
pub type __off_t = libc::c_long;
#[no_mangle]
pub static mut program_name: *const libc::c_char = 0 as *const libc::c_char;
#[no_mangle]
pub fn set_program_name(argv0: *const libc::c_char) {
    if argv0.is_null() {
        unsafe {
            fputs(
                b"A NULL argv[0] was passed through an exec system call.\n\0" as *const u8
                    as *const libc::c_char,
                stderr,
            );
            abort();
        }
    }

    let slash = unsafe { strrchr(argv0, '/' as i32) };
    let base = if !slash.is_null() {
        unsafe { slash.offset(1) }
    } else {
        argv0
    };

    if unsafe { base.offset_from(argv0) } >= 7
        && unsafe {
            strncmp(
                base.offset(-7),
                b"/.libs/\0" as *const u8 as *const libc::c_char,
                7,
            ) == 0
        }
    {
        let mut argv0_mut = argv0;
        argv0_mut = base;
        if unsafe {
            strncmp(
                base,
                b"lt-\0" as *const u8 as *const libc::c_char,
                3,
            ) == 0
        } {
            argv0_mut = unsafe { base.offset(3) };
            unsafe {
                program_invocation_short_name = argv0_mut as *mut libc::c_char;
            }
        }
        unsafe {
            program_name = argv0_mut;
            program_invocation_name = argv0_mut as *mut libc::c_char;
        }
    } else {
        unsafe {
            program_name = argv0;
            program_invocation_name = argv0 as *mut libc::c_char;
        }
    }
}
