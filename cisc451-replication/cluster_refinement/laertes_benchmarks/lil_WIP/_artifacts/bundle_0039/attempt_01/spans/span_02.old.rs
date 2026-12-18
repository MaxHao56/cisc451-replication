unsafe extern "C" fn do_system(mut argc: size_t,
                               mut argv: *mut *mut std::os::raw::c_char)
 -> *mut std::os::raw::c_char {
    let mut cmd: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut cmdlen: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut i: size_t = 0;
    let mut p: *mut FILE = 0 as *mut FILE;
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        let mut len: size_t = strlen(*argv.offset(i as isize));
        if i != 0 as std::os::raw::c_int as std::os::raw::c_ulong {
            cmd =
                realloc(cmd as *mut std::os::raw::c_void,
                        (cmdlen + 1 as std::os::raw::c_int) as std::os::raw::c_ulong) as
                    *mut std::os::raw::c_char;
            let fresh0 = cmdlen;
            cmdlen = cmdlen + 1;
            *cmd.offset(fresh0 as isize) = ' ' as i32 as std::os::raw::c_char
        }
        cmd =
            realloc(cmd as *mut std::os::raw::c_void,
                    (cmdlen as std::os::raw::c_ulong).wrapping_add(len)) as
                *mut std::os::raw::c_char;
        memcpy(cmd.offset(cmdlen as isize) as *mut std::os::raw::c_void,
               *argv.offset(i as isize) as *const std::os::raw::c_void, len);
        cmdlen =
            (cmdlen as std::os::raw::c_ulong).wrapping_add(len) as std::os::raw::c_int as
                std::os::raw::c_int;
        i = i.wrapping_add(1)
    }
    cmd =
        realloc(cmd as *mut std::os::raw::c_void,
                (cmdlen + 1 as std::os::raw::c_int) as std::os::raw::c_ulong) as
            *mut std::os::raw::c_char;
    *cmd.offset(cmdlen as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
    p = popen(cmd, b"r\x00" as *const u8 as *const std::os::raw::c_char);
    free(cmd as *mut std::os::raw::c_void);
    if !p.is_null() {
        let mut retval: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
        let mut size: size_t = 0 as std::os::raw::c_int as size_t;
        let mut buff: [std::os::raw::c_char; 1024] = [0; 1024];
        let mut bytes: ssize_t = 0;
        loop  {
            bytes =
                fread(buff.as_mut_ptr() as *mut std::os::raw::c_void,
                      1 as std::os::raw::c_int as std::os::raw::c_ulong,
                      1024 as std::os::raw::c_int as std::os::raw::c_ulong, p) as ssize_t;
            if !(bytes != 0) { break ; }
            retval =
                realloc(retval as *mut std::os::raw::c_void,
                        size.wrapping_add(bytes as std::os::raw::c_ulong)) as
                    *mut std::os::raw::c_char;
            memcpy(retval.offset(size as isize) as *mut std::os::raw::c_void,
                   buff.as_mut_ptr() as *const std::os::raw::c_void,
                   bytes as std::os::raw::c_ulong);
            size =
                (size as std::os::raw::c_ulong).wrapping_add(bytes as std::os::raw::c_ulong)
                    as size_t as size_t
        }
        retval =
            realloc(retval as *mut std::os::raw::c_void,
                    size.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong)) as
                *mut std::os::raw::c_char;
        *retval.offset(size as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
        pclose(p);
        return retval
    } else { return 0 as *mut std::os::raw::c_char };
}