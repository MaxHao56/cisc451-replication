


use ::libc;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn __errno_location() -> *mut libc::c_int;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn _exit(_: libc::c_int) -> !;
    fn gettext(__msgid: *const libc::c_char) -> *mut libc::c_char;
    fn close_stream(stream: *mut FILE) -> libc::c_int;
    fn error(
        __status: libc::c_int,
        __errnum: libc::c_int,
        __format: *const libc::c_char,
        _: ...
    );
    static mut exit_failure: libc::c_int;
    fn quotearg_colon(arg: *const libc::c_char) -> *mut libc::c_char;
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
pub const SANITIZE_ADDRESS: C2RustUnnamed = 0;
pub type C2RustUnnamed = libc::c_uint;
static mut file_name: *const libc::c_char = 0 as *const libc::c_char;
#[no_mangle]
use std::sync::Mutex;

static FILE_NAME: Mutex<Option<String>> = Mutex::new(None);

pub fn close_stdout_set_file_name(file: &str) {
    let mut file_name_guard = FILE_NAME.lock().unwrap();
    *file_name_guard = Some(file.to_string());
}

static mut ignore_EPIPE: bool = false;
#[no_mangle]
use std::sync::atomic::{AtomicBool, Ordering};

static IGNORE_EPIPE: AtomicBool = AtomicBool::new(false);

pub fn close_stdout_set_ignore_EPIPE(ignore: bool) {
    IGNORE_EPIPE.store(ignore, Ordering::Relaxed);
}

#[no_mangle]
pub fn close_stdout() {
    unsafe {
        if close_stream(stdout) != 0
            && !(ignore_EPIPE
                && *__errno_location() == 32)
        {
            let write_error = gettext(
                b"write error\0" as *const u8 as *const libc::c_char,
            );
            let file_name_ptr = file_name;
            if !file_name_ptr.is_null() {
                error(
                    0,
                    *__errno_location(),
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    quotearg_colon(file_name_ptr),
                    write_error,
                );
                error(
                    0,
                    *__errno_location(),
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    quotearg_colon(file_name_ptr),
                    write_error,
                );
            } else {
                error(
                    0,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    write_error,
                );
                error(
                    0,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    write_error,
                );
            }
            _exit(exit_failure);
        }
        if SANITIZE_ADDRESS == 0 && close_stream(stderr) != 0 {
            _exit(exit_failure);
        }
    }
}

