unsafe fn main_0(mut argc: std::os::raw::c_int, mut argv: *mut *mut std::os::raw::c_char)
 -> std::os::raw::c_int {
    let mut display: *mut Display = 0 as *mut Display;
    let mut status: std::os::raw::c_int = 0;
    let mut color: XColor =
        XColor{pixel: 0, red: 0, green: 0, blue: 0, flags: 0, pad: 0,};
    let mut cmap: Colormap = 0;
    let mut i: std::os::raw::c_int = 0;
    let mut r: std::os::raw::c_int = 0;
    let mut g: std::os::raw::c_int = 0;
    let mut b: std::os::raw::c_int = 0;
    i = 1 as std::os::raw::c_int;
    while i < argc {
        if strncmp(*argv.offset(i as isize),
                   b"-h\x00" as *const u8 as *const std::os::raw::c_char,
                   2 as std::os::raw::c_int as std::os::raw::c_ulong) == 0 as std::os::raw::c_int {
            fprintf(stderr,
                    b"grabc 1.1 by Muhammad A Muquit\n\x00" as *const u8 as
                        *const std::os::raw::c_char);
            exit(1 as std::os::raw::c_int);
        }
        i += 1
    }
    display = XOpenDisplay(0 as *mut std::os::raw::c_void as *mut std::os::raw::c_char);
    cmap =
        (*(*(display as
                 _XPrivDisplay)).screens.offset((*(display as
                                                       _XPrivDisplay)).default_screen
                                                    as isize)).cmap;
    XSetErrorHandler(Some(MXError as
                              unsafe extern "C" fn(_: *mut Display,
                                                   _: *mut XErrorEvent)
                                  -> std::os::raw::c_int));
    if display.is_null() {
        fprintf(stderr,
                b"Failed to open local DISPLAY!\'n\x00" as *const u8 as
                    *const std::os::raw::c_char);
        exit(1 as std::os::raw::c_int);
    }
    status = getWindowColor(display, &mut color);
    if status == 1 as std::os::raw::c_int {
        XQueryColor(display, cmap, &mut color);
        r = color.red as std::os::raw::c_int >> 8 as std::os::raw::c_int;
        g = color.green as std::os::raw::c_int >> 8 as std::os::raw::c_int;
        b = color.blue as std::os::raw::c_int >> 8 as std::os::raw::c_int;
        fprintf(stdout,
                b"#%02x%02x%02x\n\x00" as *const u8 as *const std::os::raw::c_char, r,
                g, b);
        fflush(stdout);
        /*
        ** write the values in decimal on stderr
        */
        fprintf(stderr, b"%d,%d,%d\n\x00" as *const u8 as *const std::os::raw::c_char,
                r, g, b);
    } else {
        fprintf(stderr,
                b"Failed to grab color!\n\x00" as *const u8 as
                    *const std::os::raw::c_char);
    }
    return 0 as std::os::raw::c_int;
}