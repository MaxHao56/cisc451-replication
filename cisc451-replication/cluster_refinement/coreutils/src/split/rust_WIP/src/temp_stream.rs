use ::libc;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn fdopen(__fd: libc::c_int, __modes: *const libc::c_char) -> *mut FILE;
    fn clearerr_unlocked(__stream: *mut FILE);
    fn fileno(__stream: *mut FILE) -> libc::c_int;
    fn rpl_fseeko(fp: *mut FILE, offset: off_t, whence: libc::c_int) -> libc::c_int;
    fn realloc(_: *mut libc::c_void, _: libc::c_ulong) -> *mut libc::c_void;
    fn free(_: *mut libc::c_void);
    fn mkstemp_safer(_: *mut libc::c_char) -> libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
    fn unlink(__name: *const libc::c_char) -> libc::c_int;
    fn ftruncate(__fd: libc::c_int, __length: __off_t) -> libc::c_int;
    fn quotearg_style(s: quoting_style, arg: *const libc::c_char) -> *mut libc::c_char;
    fn error(
        __status: libc::c_int,
        __errnum: libc::c_int,
        __format: *const libc::c_char,
        _: ...
    );
    fn __errno_location() -> *mut libc::c_int;
    fn gettext(__msgid: *const libc::c_char) -> *mut libc::c_char;
    fn path_search(
        tmpl: *mut libc::c_char,
        tmpl_len: size_t,
        dir: *const libc::c_char,
        pfx: *const libc::c_char,
        try_tmpdir: bool,
    ) -> libc::c_int;
}
pub type size_t = libc::c_ulong;
pub type __off_t = libc::c_long;
pub type __off64_t = libc::c_long;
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
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type off_t = __off_t;
pub type quoting_style = libc::c_uint;
pub const custom_quoting_style: quoting_style = 10;
pub const clocale_quoting_style: quoting_style = 9;
pub const locale_quoting_style: quoting_style = 8;
pub const escape_quoting_style: quoting_style = 7;
pub const c_maybe_quoting_style: quoting_style = 6;
pub const c_quoting_style: quoting_style = 5;
pub const shell_escape_always_quoting_style: quoting_style = 4;
pub const shell_escape_quoting_style: quoting_style = 3;
pub const shell_always_quoting_style: quoting_style = 2;
pub const shell_quoting_style: quoting_style = 1;
pub const literal_quoting_style: quoting_style = 0;
fn record_or_unlink_tempfile(
    fn_0: *const libc::c_char,
    _fp: *mut FILE,
) {
    unsafe { unlink(fn_0) };
}
#[no_mangle]
pub fn temp_stream(
    fp: *mut *mut FILE,
    file_name: *mut *mut libc::c_char,
) -> bool {
    static mut TEMPFILE: *mut libc::c_char = 0 as *const libc::c_char
        as *mut libc::c_char;
    static mut TMP_FP: *mut FILE = 0 as *const FILE as *mut FILE;
    unsafe {
        if TEMPFILE.is_null() {
            's_103: {
                let mut tempbuf: *mut libc::c_char = 0 as *mut libc::c_char;
                let mut tempbuf_len: size_t = 128 as libc::c_int as size_t;
                loop {
                    tempbuf = realloc(tempbuf as *mut libc::c_void, tempbuf_len)
                        as *mut libc::c_char;
                    if tempbuf.is_null() {
                        if 0 != 0 {
                            error(
                                0 as libc::c_int,
                                *__errno_location(),
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if 0 as libc::c_int != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                        } else {
                            let __errstatus: libc::c_int = 0 as libc::c_int;
                            error(
                                __errstatus,
                                *__errno_location(),
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            let __errstatus: libc::c_int = 0 as libc::c_int;
                            error(
                                __errstatus,
                                *__errno_location(),
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                        };
                        return 0 as libc::c_int != 0;
                    }
                    if path_search(
                        tempbuf,
                        tempbuf_len,
                        0 as *const libc::c_char,
                        b"cutmp\0" as *const u8 as *const libc::c_char,
                        1 as libc::c_int != 0,
                    ) == 0 as libc::c_int
                    {
                        break;
                    }
                    if *__errno_location() != 22 as libc::c_int
                        || ((4096 as libc::c_int / 2 as libc::c_int) as libc::c_ulong)
                            < tempbuf_len
                    {
                        if 0 != 0 {
                            error(
                                0 as libc::c_int,
                                if *__errno_location() == 22 as libc::c_int {
                                    36 as libc::c_int
                                } else {
                                    *__errno_location()
                                },
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if 0 as libc::c_int != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                        } else {
                            let __errstatus: libc::c_int = 0 as libc::c_int;
                            error(
                                __errstatus,
                                if *__errno_location() == 22 as libc::c_int {
                                    36 as libc::c_int
                                } else {
                                    *__errno_location()
                                },
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            let __errstatus: libc::c_int = 0 as libc::c_int;
                            error(
                                __errstatus,
                                if *__errno_location() == 22 as libc::c_int {
                                    36 as libc::c_int
                                } else {
                                    *__errno_location()
                                },
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                        };
                        return 0 as libc::c_int != 0;
                    }
                }
                TEMPFILE = tempbuf;
                let fd: libc::c_int = mkstemp_safer(tempbuf);
                if fd < 0 as libc::c_int {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"failed to create temporary file %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if 0 as libc::c_int != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                    } else {
                        let __errstatus: libc::c_int = 0 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"failed to create temporary file %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        let __errstatus: libc::c_int = 0 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"failed to create temporary file %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                    };
                };
                TMP_FP = fdopen(
                    fd,
                    if 0 as libc::c_int != 0 {
                        b"w+b\0" as *const u8 as *const libc::c_char
                    } else {
                        b"w+\0" as *const u8 as *const libc::c_char
                    },
                );
                if TMP_FP.is_null() {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"failed to open %s for writing\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if 0 as libc::c_int != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                    } else {
                        let __errstatus: libc::c_int = 0 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"failed to open %s for writing\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        let __errstatus: libc::c_int = 0 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"failed to open %s for writing\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempbuf),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                    };
                    close(fd);
                    unlink(tempbuf);
                } else {
                    record_or_unlink_tempfile(tempbuf, TMP_FP);
                    break 's_103;
                }
                free(tempbuf as *mut libc::c_void);
                TEMPFILE = 0 as *mut libc::c_char;
                return 0 as libc::c_int != 0;
            }
        } else {
            clearerr_unlocked(TMP_FP);
            if rpl_fseeko(TMP_FP, 0 as libc::c_int as off_t, 0 as libc::c_int)
                < 0 as libc::c_int
                || ftruncate(fileno(TMP_FP), 0 as libc::c_int as __off_t) < 0 as libc::c_int
            {
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"failed to rewind stream for %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, TEMPFILE),
                    );
                    if 0 as libc::c_int != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    let __errstatus: libc::c_int = 0 as libc::c_int;
                    error(
                        __errstatus,
                        *__errno_location(),
                        gettext(
                            b"failed to rewind stream for %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, TEMPFILE),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    let __errstatus: libc::c_int = 0 as libc::c_int;
                    error(
                        __errstatus,
                        *__errno_location(),
                        gettext(
                            b"failed to rewind stream for %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, TEMPFILE),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                };
                return 0 as libc::c_int != 0;
            }
        }
    }
    unsafe {
        *fp = TMP_FP;
    }
    if !file_name.is_null() {
        unsafe {
            *file_name = TEMPFILE;
        }
    }
    return 1 as libc::c_int != 0;
}
