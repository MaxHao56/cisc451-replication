unsafe extern "C" fn selectWindow(mut display: *mut Display,
                                  mut x: *mut std::os::raw::c_int,
                                  mut y: *mut std::os::raw::c_int) -> Window {
    let mut target_cursor: Cursor = 0;
    let mut status: std::os::raw::c_int = 0;
    let mut target_window: Window = 0;
    let mut root_window: Window = 0;
    let mut event: XEvent = _XEvent{type_0: 0,};
    target_window = 0 as *mut std::os::raw::c_void as Window;
    if cross_cursor == 0 as *mut std::os::raw::c_void as Cursor {
        cross_cursor =
            XCreateFontCursor(display, 130 as std::os::raw::c_int as std::os::raw::c_uint);
        if cross_cursor == 0 as *mut std::os::raw::c_void as Cursor {
            fprintf(stderr,
                    b"Failed to create Cross Cursor!\n\x00" as *const u8 as
                        *const std::os::raw::c_char);
            return 0 as *mut std::os::raw::c_void as Window
        }
    }
    target_cursor = cross_cursor;
    root_window = XRootWindow(display, XDefaultScreen(display));
    status =
        XGrabPointer(display, root_window, 0 as std::os::raw::c_int,
                     ((1 as std::os::raw::c_long) << 2 as std::os::raw::c_int) as
                         std::os::raw::c_uint, 0 as std::os::raw::c_int, 1 as std::os::raw::c_int,
                     root_window, target_cursor, 0 as std::os::raw::c_long as Time);
    if status == 0 as std::os::raw::c_int {
        XAllowEvents(display, 1 as std::os::raw::c_int, 0 as std::os::raw::c_long as Time);
        XWindowEvent(display, root_window,
                     (1 as std::os::raw::c_long) << 2 as std::os::raw::c_int, &mut event);
        if event.type_0 == 4 as std::os::raw::c_int {
            target_window =
                findSubWindow(display, root_window, event.xbutton.subwindow,
                              &mut event.xbutton.x, &mut event.xbutton.y);
            if target_window == 0 as *mut std::os::raw::c_void as Window {
                fprintf(stderr,
                        b"Failed to get target window, getting root window!\n\x00"
                            as *const u8 as *const std::os::raw::c_char);
                target_window = root_window
            }
            XUngrabPointer(display, 0 as std::os::raw::c_long as Time);
        }
    } else {
        fprintf(stderr,
                b"Failed to grab mouse!\n\x00" as *const u8 as
                    *const std::os::raw::c_char);
        exit(1 as std::os::raw::c_int);
    }
    /* free things we do not need, always a good practice */
    XFreeCursor(display, cross_cursor);
    *x = event.xbutton.x;
    *y = event.xbutton.y;
    return target_window;
}