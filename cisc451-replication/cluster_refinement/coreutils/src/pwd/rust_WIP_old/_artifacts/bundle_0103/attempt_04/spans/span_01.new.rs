unsafe fn main_0(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
) -> libc::c_int {
    let mut wd: *mut libc::c_char = std::ptr::null_mut();
    let mut logical: bool = getenv(
        b"POSIXLY_CORRECT\0" as *const u8 as *const libc::c_char,
    )
    .is_null();
    set_program_name(*argv.offset(0));
    setlocale(6, b"\0" as *const u8 as *const libc::c_char);
    bindtextdomain(
        b"coreutils\0" as *const u8 as *const libc::c_char,
        b"/usr/local/share/locale\0" as *const u8 as *const libc::c_char,
    );
    textdomain(b"coreutils\0" as *const u8 as *const libc::c_char);
    atexit(Some(close_stdout));
    loop {
        let c: libc::c_int = getopt_long(
            argc,
            argv,
            b"LP\0" as *const u8 as *const libc::c_char,
            longopts.as_ptr(),
            std::ptr::null_mut::<libc::c_int>(),
        );
        if c == -1 {
            break;
        }
        match c {
            76 => {
                logical = true;
            }
            80 => {
                logical = false;
            }
            -2 => {
                usage(0);
            }
            -3 => {
                version_etc(
                    stdout,
                    b"pwd\0" as *const u8 as *const libc::c_char,
                    b"GNU coreutils\0" as *const u8 as *const libc::c_char,
                    Version,
                    proper_name_lite(
                        b"Jim Meyering\0" as *const u8 as *const libc::c_char,
                        b"Jim Meyering\0" as *const u8 as *const libc::c_char,
                    ),
                    std::ptr::null_mut::<libc::c_void>(),
                );
                exit(0);
            }
            _ => {
                usage(1);
            }
        }
    }
    if optind < argc {
        if false {
            error(
                0,
                0,
                gettext(
                    b"ignoring non-option arguments\0" as *const u8
                        as *const libc::c_char,
                ),
            );
        } else {
            error(
                0,
                0,
                gettext(
                    b"ignoring non-option arguments\0" as *const u8
                        as *const libc::c_char,
                ),
            );
            error(
                0,
                0,
                gettext(
                    b"ignoring non-option arguments\0" as *const u8
                        as *const libc::c_char,
                ),
            );
        };
    }
    if logical {
        wd = logical_getcwd();
        if !wd.is_null() {
            puts(wd);
            return 0;
        }
    }
    wd = xgetcwd();
    if !wd.is_null() {
        puts(wd);
        free(wd as *mut libc::c_void);
    } else {
        let mut file_name: *mut file_name = file_name_init();
        robust_getcwd(file_name);
        puts((*file_name).start);
        file_name_free(file_name);
    }
    0
}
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
 