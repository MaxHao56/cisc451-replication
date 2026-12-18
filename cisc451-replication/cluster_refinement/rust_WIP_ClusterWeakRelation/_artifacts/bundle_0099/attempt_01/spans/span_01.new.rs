unsafe extern "C" fn emit_ancillary_info(mut program: *const libc::c_char) {
    #[derive(Copy, Clone)]
    struct infomap {
        program: *const libc::c_char,
        node: *const libc::c_char,
    }

    let infomap_0: [infomap; 7] = [
        infomap {
            program: b"[\0" as *const u8 as *const libc::c_char,
            node: b"test invocation\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: b"coreutils\0" as *const u8 as *const libc::c_char,
            node: b"Multi-call invocation\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: b"sha224sum\0" as *const u8 as *const libc::c_char,
            node: b"sha2 utilities\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: b"sha256sum\0" as *const u8 as *const libc::c_char,
            node: b"sha2 utilities\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: b"sha384sum\0" as *const u8 as *const libc::c_char,
            node: b"sha2 utilities\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: b"sha512sum\0" as *const u8 as *const libc::c_char,
            node: b"sha2 utilities\0" as *const u8 as *const libc::c_char,
        },
        infomap {
            program: std::ptr::null(),
            node: std::ptr::null(),
        },
    ];
    let mut node: *const libc::c_char = program;
    let mut map_prog: *const infomap = infomap_0.as_ptr();
    while !((*map_prog).program).is_null()
        && strcmp(program, (*map_prog).program) != 0
    {
        map_prog = map_prog.offset(1);
    }
    if !((*map_prog).node).is_null() {
        node = (*map_prog).node;
    }
    printf(
        gettext(b"\n%s online help: <%s>\n\0" as *const u8 as *const libc::c_char),
        b"GNU coreutils\0" as *const u8 as *const libc::c_char,
        b"https://www.gnu.org/software/coreutils/\0" as *const u8 as *const libc::c_char,
    );
    let mut lc_messages: *const libc::c_char = setlocale(
        5 as libc::c_int,
        std::ptr::null(),
    );
    if !lc_messages.is_null()
        && strncmp(
            lc_messages,
            b"en_\0" as *const u8 as *const libc::c_char,
            (::core::mem::size_of::<[libc::c_char; 4]>() as libc::c_ulong)
                .wrapping_sub(1 as libc::c_int as libc::c_ulong),
        ) != 0
    {
        fputs_unlocked(
            gettext(
                b"Report any translation bugs to <https://translationproject.org/team/>\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
    }
    let mut url_program: *const libc::c_char = if strcmp(
        program,
        b"[\0" as *const u8 as *const libc::c_char,
    ) == 0
    {
        b"test\0" as *const u8 as *const libc::c_char
    } else {
        program
    };
    printf(
        gettext(b"Full documentation <%s%s>\n\0" as *const u8 as *const libc::c_char),
        b"https://www.gnu.org/software/coreutils/\0" as *const u8 as *const libc::c_char,
        url_program,
    );
    printf(
        gettext(
            b"or available locally via: info '(coreutils) %s%s'\n\0" as *const u8
                as *const libc::c_char,
        ),
        node,
        if node == program {
            b" invocation\0" as *const u8 as *const libc::c_char
        } else {
            b"\0" as *const u8 as *const libc::c_char
        },
    );
}
#[inline]
unsafe extern "C" fn usable_st_size(sb: *const stat) -> bool {
    let mode = (*sb).st_mode;
    mode & 0o170000 as libc::c_uint == 0o100000 as libc::c_uint
        || mode & 0o170000 as libc::c_uint == 0o120000 as libc::c_uint
        || mode.wrapping_sub(mode) != 0
        || false
}
#[inline]
unsafe extern "C" fn write_error() {
    let saved_errno: libc::c_int = *__errno_location();
    fflush_unlocked(stdout);
    fpurge(stdout);
    clearerr_unlocked(stdout);
    if false {
 