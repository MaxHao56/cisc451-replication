unsafe extern "C" fn findSubWindow(mut display: *mut Display,
                                   mut top_window: Window,
                                   mut window_to_check: Window,
                                   mut x: *mut std::os::raw::c_int,
                                   mut y: *mut std::os::raw::c_int) -> Window {
    let mut newx: std::os::raw::c_int = 0;
    let mut newy: std::os::raw::c_int = 0;
    let mut window: Window = 0;
    if top_window == 0 as *mut std::os::raw::c_void as Window {
        return 0 as *mut std::os::raw::c_void as Window
    }
    if window_to_check == 0 as *mut std::os::raw::c_void as Window {
        return 0 as *mut std::os::raw::c_void as Window
    }
    /* initialize automatics */
    window = window_to_check;
    while XTranslateCoordinates(display, top_window, window_to_check, *x, *y,
                                &mut newx, &mut newy, &mut window) !=
              0 as std::os::raw::c_int && window != 0 as *mut std::os::raw::c_void as Window {
        if window != 0 as *mut std::os::raw::c_void as Window {
            top_window = window_to_check;
            window_to_check = window;
            *x = newx;
            *y = newy
        }
    }
    if window == 0 as *mut std::os::raw::c_void as Window { window = window_to_check }
    *x = newx;
    *y = newy;
    return window;
}