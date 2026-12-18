unsafe extern "C" fn getWindowColor(mut display: *mut Display,
                                    mut color: *mut XColor) -> std::os::raw::c_int {
    let mut root_window: Window = 0;
    let mut target_window: Window = 0;
    let mut ximage: *mut XImage = 0 as *mut XImage;
    let mut x: std::os::raw::c_int = 0;
    let mut y: std::os::raw::c_int = 0;
    let mut status: std::os::raw::c_int = 0;
    root_window = XRootWindow(display, XDefaultScreen(display));
    target_window = selectWindow(display, &mut x, &mut y);
    if target_window == 0 as *mut std::os::raw::c_void as Window {
        return 0 as std::os::raw::c_int
    }
    ximage =
        XGetImage(display, target_window, x, y,
                  1 as std::os::raw::c_int as std::os::raw::c_uint,
                  1 as std::os::raw::c_int as std::os::raw::c_uint,
                  !(0 as std::os::raw::c_long) as std::os::raw::c_ulong, 2 as std::os::raw::c_int);
    if ximage.is_null() { return 0 as std::os::raw::c_int }
    (*color).pixel =
        Some((*ximage).f.get_pixel.expect("non-null function pointer")).expect("non-null function pointer")(ximage,
                                                                                                            0
                                                                                                                as
                                                                                                                std::os::raw::c_int,
                                                                                                            0
                                                                                                                as
                                                                                                                std::os::raw::c_int);
    Some((*ximage).f.destroy_image.expect("non-null function pointer")).expect("non-null function pointer")(ximage);
    return 1 as std::os::raw::c_int;
}