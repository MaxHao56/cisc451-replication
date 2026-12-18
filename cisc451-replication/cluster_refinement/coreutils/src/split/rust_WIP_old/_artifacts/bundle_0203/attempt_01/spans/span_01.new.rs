unsafe extern "C" fn closeout(
    mut fp: *mut FILE,
    mut fd: libc::c_int,
    mut pid: pid_t,
    mut name: *const libc::c_char,
) {
    if !fp.is_null() && rpl_fclose(fp) != 0 && !ignorable(*__errno_location()) {
        if 0 != 0 {
            error(
                1,
                *__errno_location(),
                b"%s\0" as *const u8 as *const libc::c_char,
                quotearg_n_style_colon(0, shell_escape_quoting_style, name),
            );
            if 1 != 0 {
                unreachable!();
            }
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                b"%s\0" as *const u8 as *const libc::c_char,
                quotearg_n_style_colon(0, shell_escape_quoting_style, name),
            );
            if __errstatus != 0 {
                unreachable!();
            }

            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                b"%s\0" as *const u8 as *const libc::c_char,
                quotearg_n_style_colon(0, shell_escape_quoting_style, name),
            );
            if __errstatus != 0 {
                unreachable!();
            }
        };
    }
    if fd >= 0 {
        if fp.is_null() && close(fd) < 0 {
            if 0 != 0 {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
        let mut j: libc::c_int = 0;
        j = 0;
        while j < n_open_pipes {
            if *open_pipes.offset(j as isize) == fd {
                n_open_pipes -= 1;
                *open_pipes.offset(j as isize) = *open_pipes.offset(n_open_pipes as isize);
                break;
            } else {
                j += 1;
            }
        }
    }
    if pid > 0 {
        let mut wstatus: libc::c_int = 0;
        if waitpid(pid, &mut wstatus, 0) < 0 {
            if 0 != 0 {
                error(
                    1,
                    *__errno_location(),
                    gettext(b"waiting for child process\0" as *const u8 as *const libc::c_char),
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"waiting for child process\0" as *const u8 as *const libc::c_char),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"waiting for child process\0" as *const u8 as *const libc::c_char),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        } else if ((wstatus & 0x7f) + 1) as libc::c_schar as libc::c_int >> 1 > 0 {
            let mut sig: libc::c_int = wstatus & 0x7f;
            if sig != 13 {
                let mut signame: [libc::c_char; 19] = [0; 19];
                if sig2str(sig, signame.as_mut_ptr()) != 0 {
                    sprintf(
                        signame.as_mut_ptr(),
                        b"%d\0" as *const u8 as *const libc::c_char,
                        sig,
                    );
                }
                if 0 != 0 {
                    error(
                        sig + 128,
                        0,
                        gettext(
                            b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        signame.as_mut_ptr(),
                        filter_command,
                    );
                    if sig + 128 != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = sig + 128;
                    error(
                        __errstatus,
                        0,
                        gettext(
                            b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        signame.as_mut_ptr(),
                        filter_command,
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = sig + 128;
                    error(
                        __errstatus,
                        0,
                        gettext(
                            b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        signame.as_mut_ptr(),
                        filter_command,
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
        } else if wstatus & 0x7f == 0 {
            let mut ex: libc::c_int = (wstatus & 0xff00) >> 8;
            if ex != 0 {
                if 0 != 0 {
                    error(
                        ex,
                        0,
                        gettext(
                            b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        ex,
                        filter_command,
                    );
                    if ex != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = ex;
                    error(
                        __errstatus,
                        0,
                        gettext(
                            b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        ex,
                        filter_command,
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = ex;
                    error(
                        __errstatus,
                        0,
                        gettext(
                            b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(0, shell_escape_quoting_style, name),
                        ex,
                        filter_command,
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
        } else {
            if 0 != 0 {
                error(
                    1,
                    0,
                    gettext(
                        b"unknown status from command (0x%X)\0" as *const u8
                            as *const libc::c_char,
                    ),
                    (wstatus as libc::c_uint).wrapping_add(0),
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    0,
                    gettext(
                        b"unknown status from command (0x%X)\0" as *const u8
                            as *const libc::c_char,
                    ),
                    (wstatus as libc::c_uint).wrapping_add(0),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    0,
                    gettext(
                        b"unknown status from command (0x%X)\0" as *const u8
                            as *const libc::c_char,
                    ),
                    (wstatus as libc::c_uint).wrapping_add(0),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
    }
}
unsafe extern "C" fn cwrite(
    mut new_file_flag: bool,
    mut bp: *const libc::c_char,
    mut bytes: idx_t,
) -> bool {
    if new_file_flag {
        if bp.is_null() && bytes == 0 as libc::c_int as libc::c_long
            && elide_empty_files as libc::c_int != 0
        {
            return 1 as libc::c_int != 0;
        }
        closeout(0 as *mut FILE, output_desc, filter_pid, outfile);
        next_file_name();
        output_desc = create(outfile);
        if output_desc < 0 as libc::c_int {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        outfile,
                    ),
                );
                if 1 as libc::c_int != 0 as libc::c_int {
                    unreachable!();
                } else {};
            } else {
                ({
                    let __errstatus: libc::c_int = 1 as libc::c_int;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            outfile,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
                ({
                    let __errstatus: libc::c_int = 1 as libc::c_int;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            outfile,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
    }
    if full_write(output_desc, bp as *const libc::c_void, bytes as size_t)
        == bytes as libc::c_ulong
    {
        return 1 as libc::c_int != 0
    } else {
        if !ignorable(*__errno_location()) {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        outfile,
                    ),
                );
                if 1 as libc::c_int != 0 as libc::c_int {
                    unreachable!();
                } else {};
            } else {
                ({
                    let __errstatus: libc::c_int = 1 as libc::c_int;
                    error(
                        __errstatus,
                        *__errno_location(),
 