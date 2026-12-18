            && (out_stat_buf.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint
                || (out_stat_buf.st_mode).wrapping_sub(out_stat_buf.st_mode) != 0)
        {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"%s: error truncating\0" as *const u8 as *const libc::c_char,
                ),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    name,
                ),
            );
        }
        return fd;
    } else {
        let mut fd_pair: [libc::c_int; 2] = [0; 2];
        let mut child_pid: pid_t = 0;
        let mut shell_prog: *const libc::c_char = getenv(
            b"SHELL\0" as *const u8 as *const libc::c_char,
        );
        if shell_prog.is_null() {
            shell_prog = b"/bin/sh\0" as *const u8 as *const libc::c_char;
        }
        if setenv(b"FILE\0" as *const u8 as *const libc::c_char, name, 1) != 0 {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"failed to set FILE environment variable\0" as *const u8
                        as *const libc::c_char,
                ),
            );
        }
        if verbose {
            fprintf(
                stdout,
                gettext(
                    b"executing with FILE=%s\n\0" as *const u8 as *const libc::c_char,
                ),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    name,
                ),
            );
        }
        if pipe(fd_pair.as_mut_ptr()) != 0 {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"failed to create pipe\0" as *const u8 as *const libc::c_char,
                ),
            );
        }
        child_pid = fork();
        if child_pid == 0 {
            let mut j: libc::c_int = 0;
            j = 0;
            while j < n_open_pipes {
                if close(*open_pipes.offset(j as isize)) != 0 {
                    error(
                        1,
                        *__errno_location(),
                        gettext(
                            b"closing prior pipe\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                }
                j += 1;
            }
            if close(fd_pair[1 as usize]) != 0 {
                error(
                    1,
                    *__errno_location(),
                    gettext(
                        b"closing output pipe\0" as *const u8 as *const libc::c_char,
                    ),
                );
            }
            if fd_pair[0 as usize] != 0 {
                if dup2(fd_pair[0 as usize], 0) != 0 {
                    error(
                        1,
                        *__errno_location(),
                        gettext(
                            b"moving input pipe\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                }
                if close(fd_pair[0 as usize]) != 0 {
                    error(
                        1,
                        *__errno_location(),
                        gettext(
                            b"closing input pipe\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                }
            }
            if default_SIGPIPE {
                signal(13, None);
            }
            execl(
                shell_prog,
                last_component(shell_prog),
                b"-c\0" as *const u8 as *const libc::c_char,
                filter_command,
                0 as *mut libc::c_void as *mut libc::c_char,
            );
            error(
                1,
                *__errno_location(),
                gettext(
                    b"failed to run command: \"%s -c %s\"\0" as *const u8
                        as *const libc::c_char,
                ),
                shell_prog,
                filter_command,
            );
        }
        if child_pid < 0 {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"fork system call failed\0" as *const u8 as *const libc::c_char,
                ),
            );
        }
        if close(fd_pair[0 as usize]) != 0 {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"failed to close input pipe\0" as *const u8
                        as *const libc::c_char,
                ),
            );
        }
        filter_pid = child_pid;
        if n_open_pipes as libc::c_long == open_pipes_alloc {
            open_pipes = xpalloc(
                open_pipes as *mut libc::c_void,
                &mut open_pipes_alloc,
                1 as libc::c_int as idx_t,
                if (2147483647 as libc::c_int as libc::c_long)
                    < 9223372036854775807 as libc::c_long
                {
                    2147483647 as libc::c_int as libc::c_long
                } else {
                    9223372036854775807 as libc::c_long
                },
                ::core::mem::size_of::<libc::c_int>() as libc::c_ulong as idx_t,
            ) as *mut libc::c_int;
        }
        let fresh15 = n_open_pipes;
        n_open_pipes = n_open_pipes + 1;
        *open_pipes.offset(fresh15 as isize) = fd_pair[1 as usize];
        return fd_pair[1 as usize];
    };
}
unsafe extern "C" fn closeout(
    mut fp: *mut FILE,
    mut fd: libc::c_int,
    mut pid: pid_t,
    mut name: *const libc::c_char,
) {
    if !fp.is_null() && rpl_fclose(fp) != 0 as libc::c_int
        && !ignorable(*__errno_location())
    {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                *__errno_location(),
                b"%s\0" as *const u8 as *const libc::c_char,
                quotearg_n_style_colon(
                    0 as libc::c_int,
                    shell_escape_quoting_style,
                    name,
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
                        name,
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
                        name,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    }
    if fd >= 0 as libc::c_int {
        if fp.is_null() && close(fd) < 0 as libc::c_int {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        name,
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
                            name,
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
                            name,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        let mut j: libc::c_int = 0;
        j = 0 as libc::c_int;
        while j < n_open_pipes {
            if *open_pipes.offset(j as isize) == fd {
                n_open_pipes -= 1;
                *open_pipes
                    .offset(j as isize) = *open_pipes.offset(n_open_pipes as isize);
                break;
            } else {
                j += 1;
                j;
            }
        }
    }
    if pid > 0 as libc::c_int {
        let mut wstatus: libc::c_int = 0;
        if waitpid(pid, &mut wstatus, 0 as libc::c_int) < 0 as libc::c_int {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    gettext(
                        b"waiting for child process\0" as *const u8
                            as *const libc::c_char,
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
                        gettext(
                            b"waiting for child process\0" as *const u8
                                as *const libc::c_char,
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
                        gettext(
                            b"waiting for child process\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        } else if ((wstatus & 0x7f as libc::c_int) + 1 as libc::c_int) as libc::c_schar
            as libc::c_int >> 1 as libc::c_int > 0 as libc::c_int
        {
            let mut sig: libc::c_int = wstatus & 0x7f as libc::c_int;
            if sig != 13 as libc::c_int {
                let mut signame: [libc::c_char; 19] = [0; 19];
                if sig2str(sig, signame.as_mut_ptr()) != 0 as libc::c_int {
                    sprintf(
                        signame.as_mut_ptr(),
                        b"%d\0" as *const u8 as *const libc::c_char,
                        sig,
                    );
                }
                if 0 != 0 {
                    error(
                        sig + 128 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            name,
                        ),
                        signame.as_mut_ptr(),
                        filter_command,
                    );
                    if sig + 128 as libc::c_int != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    ({
                        let __errstatus: libc::c_int = sig + 128 as libc::c_int;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                name,
                            ),
                            signame.as_mut_ptr(),
                            filter_command,
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                    ({
                        let __errstatus: libc::c_int = sig + 128 as libc::c_int;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"with FILE=%s, signal %s from command: %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                name,
                            ),
                            signame.as_mut_ptr(),
                            filter_command,
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
        } else if wstatus & 0x7f as libc::c_int == 0 as libc::c_int {
            let mut ex: libc::c_int = (wstatus & 0xff00 as libc::c_int)
                >> 8 as libc::c_int;
            if ex != 0 as libc::c_int {
                if 0 != 0 {
                    error(
                        ex,
                        0 as libc::c_int,
                        gettext(
                            b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            name,
                        ),
                        ex,
                        filter_command,
                    );
                    if ex != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    ({
                        let __errstatus: libc::c_int = ex;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                name,
                            ),
                            ex,
                            filter_command,
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                    ({
                        let __errstatus: libc::c_int = ex;
                        error(
                            __errstatus,
                            0 as libc::c_int,
                            gettext(
                                b"with FILE=%s, exit %d from command: %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                name,
                            ),
                            ex,
                            filter_command,
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
        } else {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"unknown status from command (0x%X)\0" as *const u8
                            as *const libc::c_char,
                    ),
                    (wstatus as libc::c_uint).wrapping_add(0 as libc::c_uint),
                );
                if 1 as libc::c_int != 0 as libc::c_int {
                    unreachable!();
                } else {};
            } else {
                ({
                    let __errstatus: libc::c_int = 1 as libc::c_int;
                    error(
                        __errstatus,
                        0 as libc::c_int,
                        gettext(
                            b"unknown status from command (0x%X)\0" as *const u8
                                as *const libc::c_char,
                        ),
                        (wstatus as libc::c_uint).wrapping_add(0 as libc::c_uint),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
                ({
                    let __errstatus: libc::c_int = 1 as libc::c_int;
                    error(
                        __errstatus,
                        0 as libc::c_int,
                        gettext(
                            b"unknown status from command (0x%X)\0" as *const u8
                                as *const libc::c_char,
                        ),
                        (wstatus as libc::c_uint).wrapping_add(0 as libc::c_uint),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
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
        return 0 as libc::c_int != 0;
    };
}
unsafe extern "C" fn bytes_split(
    mut n_bytes: intmax_t,
    mut rem_bytes: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut max_files: intmax_t,
) {
    let mut new_file_flag: bool = true;
    let mut filter_ok: bool = true;
    let mut opened: intmax_t = 0;
    let mut to_write: intmax_t = n_bytes + (0 < rem_bytes) as intmax_t;
    let mut eof: bool = to_write == 0;
    while !eof {
 