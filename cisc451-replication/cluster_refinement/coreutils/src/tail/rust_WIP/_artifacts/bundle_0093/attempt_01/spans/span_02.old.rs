unsafe extern "C" fn iopoll_internal(
    mut fdin: libc::c_int,
    mut fdout: libc::c_int,
    mut block: bool,
    mut broken_output: bool,
) -> libc::c_int {
    if fdin != -(1 as libc::c_int) || fdout != -(1 as libc::c_int) {} else {
        __assert_fail(
            b"fdin != -1 || fdout != -1\0" as *const u8 as *const libc::c_char,
            b"iopoll.c\0" as *const u8 as *const libc::c_char,
            63 as libc::c_int as libc::c_uint,
            (*::core::mem::transmute::<
                &[u8; 44],
                &[libc::c_char; 44],
            >(b"int iopoll_internal(int, int, _Bool, _Bool)\0"))
                .as_ptr(),
        );
    }
    'c_6989: {
        if fdin != -(1 as libc::c_int) || fdout != -(1 as libc::c_int) {} else {
            __assert_fail(
                b"fdin != -1 || fdout != -1\0" as *const u8 as *const libc::c_char,
                b"iopoll.c\0" as *const u8 as *const libc::c_char,
                63 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 44],
                    &[libc::c_char; 44],
                >(b"int iopoll_internal(int, int, _Bool, _Bool)\0"))
                    .as_ptr(),
            );
        }
    };
    let mut pfds: [pollfd; 2] = [
        {
            let mut init = pollfd {
                fd: fdin,
                events: (0x1 as libc::c_int | 0x80 as libc::c_int) as libc::c_short,
                revents: 0 as libc::c_int as libc::c_short,
            };
            init
        },
        {
            let mut init = pollfd {
                fd: fdout,
                events: 0x80 as libc::c_int as libc::c_short,
                revents: 0 as libc::c_int as libc::c_short,
            };
            init
        },
    ];
    let mut check_out_events: libc::c_int = 0x8 as libc::c_int | 0x10 as libc::c_int
        | 0x20 as libc::c_int;
    let mut ret: libc::c_int = 0 as libc::c_int;
    if !broken_output {
        pfds[1 as libc::c_int as usize].events = 0x4 as libc::c_int as libc::c_short;
        pfds[0 as libc::c_int as usize].events = pfds[1 as libc::c_int as usize].events;
        check_out_events = 0x4 as libc::c_int;
    }
    while 0 as libc::c_int <= ret || *__errno_location() == 4 as libc::c_int {
        ret = poll(
            pfds.as_mut_ptr(),
            2 as libc::c_int as nfds_t,
            if block as libc::c_int != 0 {
                -(1 as libc::c_int)
            } else {
                0 as libc::c_int
            },
        );
        if ret < 0 as libc::c_int {
            continue;
        }
        if ret == 0 as libc::c_int && !block {
            return 0 as libc::c_int;
        }
        if (0 as libc::c_int) < ret {} else {
            __assert_fail(
                b"0 < ret\0" as *const u8 as *const libc::c_char,
                b"iopoll.c\0" as *const u8 as *const libc::c_char,
                87 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 44],
                    &[libc::c_char; 44],
                >(b"int iopoll_internal(int, int, _Bool, _Bool)\0"))
                    .as_ptr(),
            );
        }
        'c_6877: {
            if (0 as libc::c_int) < ret {} else {
                __assert_fail(
                    b"0 < ret\0" as *const u8 as *const libc::c_char,
                    b"iopoll.c\0" as *const u8 as *const libc::c_char,
                    87 as libc::c_int as libc::c_uint,
                    (*::core::mem::transmute::<
                        &[u8; 44],
                        &[libc::c_char; 44],
                    >(b"int iopoll_internal(int, int, _Bool, _Bool)\0"))
                        .as_ptr(),
                );
            }
        };
        if pfds[0 as libc::c_int as usize].revents != 0 {
            return 0 as libc::c_int;
        }
        if pfds[1 as libc::c_int as usize].revents as libc::c_int & check_out_events != 0
        {
            return if broken_output as libc::c_int != 0 {
                -(2 as libc::c_int)
            } else {
                0 as libc::c_int
            };
        }
    }
    return -(3 as libc::c_int);
}