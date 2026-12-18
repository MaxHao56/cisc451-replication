unsafe extern "C" fn quotearg_buffer_restyled(
    mut buffer: *mut libc::c_char,
    mut buffersize: size_t,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
    mut quoting_style: quoting_style,
    mut flags: libc::c_int,
    mut quote_these_too: *const libc::c_uint,
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
) -> size_t {
    let mut pending_shell_escape_end: bool = false;
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut len: size_t = 0 as libc::c_int as size_t;
    let mut orig_buffersize: size_t = 0 as libc::c_int as size_t;
    let mut quote_string: *const libc::c_char = 0 as *const libc::c_char;
    let mut quote_string_len: size_t = 0 as libc::c_int as size_t;
    let mut backslash_escapes: bool = 0 as libc::c_int != 0;
    let mut unibyte_locale: bool = __ctype_get_mb_cur_max()
        == 1 as libc::c_int as libc::c_ulong;
    let mut elide_outer_quotes: bool = flags & QA_ELIDE_OUTER_QUOTES as libc::c_int
        != 0 as libc::c_int;
    let mut encountered_single_quote: bool = 0 as libc::c_int != 0;
    let mut all_c_and_shell_quote_compat: bool = 1 as libc::c_int != 0;
    's_25: loop {
        pending_shell_escape_end = 0 as libc::c_int != 0;
        let mut current_block_48: u64;
        match quoting_style as libc::c_uint {
            6 => {
                quoting_style = c_quoting_style;
                elide_outer_quotes = 1 as libc::c_int != 0;
                current_block_48 = 1283995450065962895;
            }
            5 => {
                current_block_48 = 1283995450065962895;
            }
            7 => {
                backslash_escapes = 1 as libc::c_int != 0;
                elide_outer_quotes = 0 as libc::c_int != 0;
                current_block_48 = 2989495919056355252;
            }
            8 | 9 | 10 => {
                if quoting_style as libc::c_uint
                    != custom_quoting_style as libc::c_int as libc::c_uint
                {
                    left_quote = gettext_quote(
                        b"`\0" as *const u8 as *const libc::c_char,
                        quoting_style,
                    );
                    right_quote = gettext_quote(
                        b"'\0" as *const u8 as *const libc::c_char,
                        quoting_style,
                    );
                }
                if !elide_outer_quotes {
                    quote_string = left_quote;
                    while *quote_string != 0 {
                        if len < buffersize {
                            *buffer.offset(len as isize) = *quote_string;
                        }
                        len = len.wrapping_add(1);
                        len;
                        quote_string = quote_string.offset(1);
                        quote_string;
                    }
                }
                backslash_escapes = 1 as libc::c_int != 0;
                quote_string = right_quote;
                quote_string_len = strlen(quote_string);
                current_block_48 = 2989495919056355252;
            }
            3 => {
                backslash_escapes = 1 as libc::c_int != 0;
                current_block_48 = 2694013637280298776;
            }
            1 => {
                current_block_48 = 2694013637280298776;
            }
            4 => {
                current_block_48 = 2266290538919981374;
            }
            2 => {
                current_block_48 = 14141891332124833771;
            }
            0 => {
                elide_outer_quotes = 0 as libc::c_int != 0;
                current_block_48 = 2989495919056355252;
            }
            _ => {
                abort();
            }
        }
        match current_block_48 {
            1283995450065962895 => {
                if !elide_outer_quotes {
                    if len < buffersize {
                        *buffer.offset(len as isize) = '"' as i32 as libc::c_char;
                    }
                    len = len.wrapping_add(1);
                    len;
                }
                backslash_escapes = 1 as libc::c_int != 0;
                quote_string = b"\"\0" as *const u8 as *const libc::c_char;
                quote_string_len = 1 as libc::c_int as size_t;
                current_block_48 = 2989495919056355252;
            }
            2694013637280298776 => {
                elide_outer_quotes = 1 as libc::c_int != 0;
                current_block_48 = 2266290538919981374;
            }
            _ => {}
        }
        match current_block_48 {
            2266290538919981374 => {
                if !elide_outer_quotes {
                    backslash_escapes = 1 as libc::c_int != 0;
                }
                current_block_48 = 14141891332124833771;
            }
            _ => {}
        }
        match current_block_48 {
            14141891332124833771 => {
                quoting_style = shell_always_quoting_style;
                if !elide_outer_quotes {
                    if len < buffersize {
                        *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                    }
                    len = len.wrapping_add(1);
                    len;
                }
                quote_string = b"'\0" as *const u8 as *const libc::c_char;
                quote_string_len = 1 as libc::c_int as size_t;
            }
            _ => {}
        }
        i = 0 as libc::c_int as size_t;
        while if argsize == 18446744073709551615 as libc::c_ulong {
            (*arg.offset(i as isize) as libc::c_int == '\0' as i32) as libc::c_int
        } else {
            (i == argsize) as libc::c_int
        } == 0
        {
            let mut c: libc::c_uchar = 0;
            let mut esc: libc::c_uchar = 0;
            let mut is_right_quote: bool = 0 as libc::c_int != 0;
            let mut escaping: bool = 0 as libc::c_int != 0;
            let mut c_and_shell_quote_compat: bool = 0 as libc::c_int != 0;
            if backslash_escapes as libc::c_int != 0
                && quoting_style as libc::c_uint
                    != shell_always_quoting_style as libc::c_int as libc::c_uint
                && quote_string_len != 0
                && i.wrapping_add(quote_string_len)
                    <= (if argsize == 18446744073709551615 as libc::c_ulong
                        && (1 as libc::c_int as libc::c_ulong) < quote_string_len
                    {
                        argsize = strlen(arg);
                        argsize
                    } else {
                        argsize
                    })
                && memcmp(
                    arg.offset(i as isize) as *const libc::c_void,
                    quote_string as *const libc::c_void,
                    quote_string_len,
                ) == 0 as libc::c_int
            {
                if elide_outer_quotes {
                    current_block = 7928555609993211441;
                    break 's_25;
                }
                is_right_quote = 1 as libc::c_int != 0;
            }
            c = *arg.offset(i as isize) as libc::c_uchar;
            match c as libc::c_int {
                0 => {
                    if backslash_escapes {
                        if elide_outer_quotes {
                            current_block = 7928555609993211441;
                            break 's_25;
                        }
                        escaping = 1 as libc::c_int != 0;
                        if quoting_style as libc::c_uint
                            == shell_always_quoting_style as libc::c_int as libc::c_uint
                            && !pending_shell_escape_end
                        {
                            if len < buffersize {
                                *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                            if len < buffersize {
                                *buffer.offset(len as isize) = '$' as i32 as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                            if len < buffersize {
                                *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                            pending_shell_escape_end = 1 as libc::c_int != 0;
                        }
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\\' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if quoting_style as libc::c_uint
                            != shell_always_quoting_style as libc::c_int as libc::c_uint
                            && i.wrapping_add(1 as libc::c_int as libc::c_ulong)
                                < argsize
                            && '0' as i32
                                <= *arg
                                    .offset(
                                        i.wrapping_add(1 as libc::c_int as libc::c_ulong) as isize,
                                    ) as libc::c_int
                            && *arg
                                .offset(
                                    i.wrapping_add(1 as libc::c_int as libc::c_ulong) as isize,
                                ) as libc::c_int <= '9' as i32
                        {
                            if len < buffersize {
                                *buffer.offset(len as isize) = '0' as i32 as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                            if len < buffersize {
                                *buffer.offset(len as isize) = '0' as i32 as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                        }
                        c = '0' as i32 as libc::c_uchar;
                        current_block = 253337042034819032;
                    } else if flags & QA_ELIDE_NULL_BYTES as libc::c_int != 0 {
                        current_block = 13619784596304402172;
                    } else {
                        current_block = 253337042034819032;
                    }
                }
                63 => {
                    match quoting_style as libc::c_uint {
                        2 => {
                            current_block = 17954593875197965021;
                            match current_block {
                                17954593875197965021 => {
                                    if elide_outer_quotes {
                                        current_block = 7928555609993211441;
                                        break 's_25;
                                    }
                                }
                                _ => {
                                    if flags & QA_SPLIT_TRIGRAPHS as libc::c_int != 0
                                        && i.wrapping_add(2 as libc::c_int as libc::c_ulong)
                                            < argsize
                                        && *arg
                                            .offset(
                                                i.wrapping_add(1 as libc::c_int as libc::c_ulong) as isize,
                                            ) as libc::c_int == '?' as i32
                                    {
                                        match *arg
                                            .offset(
                                                i.wrapping_add(2 as libc::c_int as libc::c_ulong) as isize,
                                            ) as libc::c_int
                                        {
                                            33 | 39 | 40 | 41 | 45 | 47 | 60 | 61 | 62 => {
                                                if elide_outer_quotes {
                                                    current_block = 7928555609993211441;
                                                    break 's_25;
                                                }
                                                c = *arg
                                                    .offset(
                                                        i.wrapping_add(2 as libc::c_int as libc::c_ulong) as isize,
                                                    ) as libc::c_uchar;
                                                i = (i as libc::c_ulong)
                                                    .wrapping_add(2 as libc::c_int as libc::c_ulong) as size_t
                                                    as size_t;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '?' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '"' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '"' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '?' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                            current_block = 253337042034819032;
                        }
                        5 => {
                            current_block = 14514781131754033399;
                            match current_block {
                                17954593875197965021 => {
                                    if elide_outer_quotes {
                                        current_block = 7928555609993211441;
                                        break 's_25;
                                    }
                                }
                                _ => {
                                    if flags & QA_SPLIT_TRIGRAPHS as libc::c_int != 0
                                        && i.wrapping_add(2 as libc::c_int as libc::c_ulong)
                                            < argsize
                                        && *arg
                                            .offset(
                                                i.wrapping_add(1 as libc::c_int as libc::c_ulong) as isize,
                                            ) as libc::c_int == '?' as i32
                                    {
                                        match *arg
                                            .offset(
                                                i.wrapping_add(2 as libc::c_int as libc::c_ulong) as isize,
                                            ) as libc::c_int
                                        {
                                            33 | 39 | 40 | 41 | 45 | 47 | 60 | 61 | 62 => {
                                                if elide_outer_quotes {
                                                    current_block = 7928555609993211441;
                                                    break 's_25;
                                                }
                                                c = *arg
                                                    .offset(
                                                        i.wrapping_add(2 as libc::c_int as libc::c_ulong) as isize,
                                                    ) as libc::c_uchar;
                                                i = (i as libc::c_ulong)
                                                    .wrapping_add(2 as libc::c_int as libc::c_ulong) as size_t
                                                    as size_t;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '?' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '"' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '"' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                                if len < buffersize {
                                                    *buffer.offset(len as isize) = '?' as i32 as libc::c_char;
                                                }
                                                len = len.wrapping_add(1);
                                                len;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                            current_block = 253337042034819032;
                        }
                        _ => {
                            current_block = 253337042034819032;
                        }
                    }
                }
                7 => {
                    esc = 'a' as i32 as libc::c_uchar;
                    current_block = 1190876092451756080;
                }
                8 => {
                    esc = 'b' as i32 as libc::c_uchar;
                    current_block = 1190876092451756080;
                }
                12 => {
                    esc = 'f' as i32 as libc::c_uchar;
                    current_block = 1190876092451756080;
                }
                10 => {
                    esc = 'n' as i32 as libc::c_uchar;
                    current_block = 9215498979640025612;
                }
                13 => {
                    esc = 'r' as i32 as libc::c_uchar;
                    current_block = 9215498979640025612;
                }
                9 => {
                    esc = 't' as i32 as libc::c_uchar;
                    current_block = 9215498979640025612;
                }
                11 => {
                    esc = 'v' as i32 as libc::c_uchar;
                    current_block = 1190876092451756080;
                }
                92 => {
                    esc = c;
                    if quoting_style as libc::c_uint
                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                    {
                        if elide_outer_quotes {
                            current_block = 7928555609993211441;
                            break 's_25;
                        }
                        current_block = 4476262310586904498;
                    } else if backslash_escapes as libc::c_int != 0
                        && elide_outer_quotes as libc::c_int != 0
                        && quote_string_len != 0
                    {
                        current_block = 4476262310586904498;
                    } else {
                        current_block = 9215498979640025612;
                    }
                }
                123 | 125 => {
                    if if argsize == 18446744073709551615 as libc::c_ulong {
                        (*arg.offset(1 as libc::c_int as isize) as libc::c_int
                            == '\0' as i32) as libc::c_int
                    } else {
                        (argsize == 1 as libc::c_int as libc::c_ulong) as libc::c_int
                    } == 0
                    {
                        current_block = 253337042034819032;
                    } else {
                        current_block = 16442922512115311366;
                    }
                }
                35 | 126 => {
                    current_block = 16442922512115311366;
                }
                32 => {
                    current_block = 4634307283396172174;
                }
                33 => {
                    current_block = 7549413860336125482;
                }
                34 | 36 | 38 | 40 | 41 | 42 | 59 | 60 | 61 => {
                    current_block = 13059411171234995867;
                }
                62 | 91 | 94 => {
                    current_block = 16620298045565028098;
                }
                96 | 124 => {
                    current_block = 15155215915847730705;
                }
                39 => {
                    encountered_single_quote = 1 as libc::c_int != 0;
                    c_and_shell_quote_compat = 1 as libc::c_int != 0;
                    if quoting_style as libc::c_uint
                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                    {
                        if elide_outer_quotes {
                            current_block = 7928555609993211441;
                            break 's_25;
                        }
                        if buffersize != 0 && orig_buffersize == 0 {
                            orig_buffersize = buffersize;
                            buffersize = 0 as libc::c_int as size_t;
                        }
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\\' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        pending_shell_escape_end = 0 as libc::c_int != 0;
                        current_block = 253337042034819032;
                    } else {
                        current_block = 253337042034819032;
                    }
                }
                37 | 43 | 44 | 45 | 46 | 47 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
                | 57 | 58 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76
                | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                | 93 | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107
                | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119
                | 120 | 121 | 122 => {
                    c_and_shell_quote_compat = 1 as libc::c_int != 0;
                    current_block = 253337042034819032;
                }
                _ => {
                    let mut m: size_t = 0;
                    let mut printable: bool = false;
                    if unibyte_locale {
                        m = 1 as libc::c_int as size_t;
                        printable = *(*__ctype_b_loc()).offset(c as libc::c_int as isize)
                            as libc::c_int
                            & _ISprint as libc::c_int as libc::c_ushort as libc::c_int
                            != 0 as libc::c_int;
                    } else {
                        let mut mbstate: mbstate_t = mbstate_t {
                            __count: 0,
                            __value: C2RustUnnamed { __wch: 0 },
                        };
                        mbszero(&mut mbstate);
                        m = 0 as libc::c_int as size_t;
                        printable = 1 as libc::c_int != 0;
                        if argsize == 18446744073709551615 as libc::c_ulong {
                            argsize = strlen(arg);
                        }
                        let mut w: char32_t = 0;
                        let mut bytes: size_t = rpl_mbrtoc32(
                            &mut w,
                            &*arg.offset(i.wrapping_add(m) as isize),
                            argsize.wrapping_sub(i.wrapping_add(m)),
                            &mut mbstate,
                        );
                        if !(bytes == 0 as libc::c_int as libc::c_ulong) {
                            if bytes == -(1 as libc::c_int) as size_t {
                                printable = 0 as libc::c_int != 0;
                            } else if bytes == -(2 as libc::c_int) as size_t {
                                printable = 0 as libc::c_int != 0;
                                while i.wrapping_add(m) < argsize
                                    && *arg.offset(i.wrapping_add(m) as isize) as libc::c_int
                                        != 0
                                {
                                    m = m.wrapping_add(1);
                                    m;
                                }
                            } else {
                                if '[' as i32 == 0x5b as libc::c_int
                                    && elide_outer_quotes as libc::c_int != 0
                                    && quoting_style as libc::c_uint
                                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                                {
                                    let mut j: size_t = 0;
                                    j = 1 as libc::c_int as size_t;
                                    while j < bytes {
                                        match *arg
                                            .offset(i.wrapping_add(m).wrapping_add(j) as isize)
                                            as libc::c_int
                                        {
                                            91 | 92 | 94 | 96 | 124 => {
                                                current_block = 7928555609993211441;
                                                break 's_25;
                                            }
                                            _ => {}
                                        }
                                        j = j.wrapping_add(1);
                                        j;
                                    }
                                }
                                if c32isprint(w) == 0 {
                                    printable = 0 as libc::c_int != 0;
                                }
                                m = (m as libc::c_ulong).wrapping_add(bytes) as size_t
                                    as size_t;
                            }
                        }
                    }
                    c_and_shell_quote_compat = printable;
                    if (1 as libc::c_int as libc::c_ulong) < m
                        || backslash_escapes as libc::c_int != 0 && !printable
                    {
                        let mut ilim: size_t = i.wrapping_add(m);
                        loop {
                            if backslash_escapes as libc::c_int != 0 && !printable {
                                if elide_outer_quotes {
                                    current_block = 7928555609993211441;
                                    break 's_25;
                                }
                                escaping = 1 as libc::c_int != 0;
                                if quoting_style as libc::c_uint
                                    == shell_always_quoting_style as libc::c_int as libc::c_uint
                                    && !pending_shell_escape_end
                                {
                                    if len < buffersize {
                                        *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                                    }
                                    len = len.wrapping_add(1);
                                    len;
                                    if len < buffersize {
                                        *buffer.offset(len as isize) = '$' as i32 as libc::c_char;
                                    }
                                    len = len.wrapping_add(1);
                                    len;
                                    if len < buffersize {
                                        *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                                    }
                                    len = len.wrapping_add(1);
                                    len;
                                    pending_shell_escape_end = 1 as libc::c_int != 0;
                                }
                                if len < buffersize {
                                    *buffer.offset(len as isize) = '\\' as i32 as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                if len < buffersize {
                                    *buffer
                                        .offset(
                                            len as isize,
                                        ) = ('0' as i32 + (c as libc::c_int >> 6 as libc::c_int))
                                        as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                if len < buffersize {
                                    *buffer
                                        .offset(
                                            len as isize,
                                        ) = ('0' as i32
                                        + (c as libc::c_int >> 3 as libc::c_int & 7 as libc::c_int))
                                        as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                c = ('0' as i32 + (c as libc::c_int & 7 as libc::c_int))
                                    as libc::c_uchar;
                            } else if is_right_quote {
                                if len < buffersize {
                                    *buffer.offset(len as isize) = '\\' as i32 as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                is_right_quote = 0 as libc::c_int != 0;
                            }
                            if ilim <= i.wrapping_add(1 as libc::c_int as libc::c_ulong)
                            {
                                break;
                            }
                            if pending_shell_escape_end as libc::c_int != 0 && !escaping
                            {
                                if len < buffersize {
                                    *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                if len < buffersize {
                                    *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                                }
                                len = len.wrapping_add(1);
                                len;
                                pending_shell_escape_end = 0 as libc::c_int != 0;
                            }
                            if len < buffersize {
                                *buffer.offset(len as isize) = c as libc::c_char;
                            }
                            len = len.wrapping_add(1);
                            len;
                            i = i.wrapping_add(1);
                            c = *arg.offset(i as isize) as libc::c_uchar;
                        }
                        current_block = 4476262310586904498;
                    } else {
                        current_block = 253337042034819032;
                    }
                }
            }
            match current_block {
                16442922512115311366 => {
                    if i != 0 as libc::c_int as libc::c_ulong {
                        current_block = 253337042034819032;
                    } else {
                        current_block = 4634307283396172174;
                    }
                }
                9215498979640025612 => {
                    if quoting_style as libc::c_uint
                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                        && elide_outer_quotes as libc::c_int != 0
                    {
                        current_block = 7928555609993211441;
                        break 's_25;
                    }
                    current_block = 1190876092451756080;
                }
                _ => {}
            }
            match current_block {
                1190876092451756080 => {
                    if backslash_escapes {
                        c = esc;
                        current_block = 3173013908131212616;
                    } else {
                        current_block = 253337042034819032;
                    }
                }
                4634307283396172174 => {
                    c_and_shell_quote_compat = 1 as libc::c_int != 0;
                    current_block = 7549413860336125482;
                }
                _ => {}
            }
            match current_block {
                7549413860336125482 => {
                    current_block = 13059411171234995867;
                }
                _ => {}
            }
            match current_block {
                13059411171234995867 => {
                    current_block = 16620298045565028098;
                }
                _ => {}
            }
            match current_block {
                16620298045565028098 => {
                    current_block = 15155215915847730705;
                }
                _ => {}
            }
            match current_block {
                15155215915847730705 => {
                    if quoting_style as libc::c_uint
                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                        && elide_outer_quotes as libc::c_int != 0
                    {
                        current_block = 7928555609993211441;
                        break 's_25;
                    }
                    current_block = 253337042034819032;
                }
                _ => {}
            }
            match current_block {
                253337042034819032 => {
                    if !((backslash_escapes as libc::c_int != 0
                        && quoting_style as libc::c_uint
                            != shell_always_quoting_style as libc::c_int as libc::c_uint
                        || elide_outer_quotes as libc::c_int != 0)
                        && !quote_these_too.is_null()
                        && *quote_these_too
                            .offset(
                                (c as libc::c_ulong)
                                    .wrapping_div(
                                        (::core::mem::size_of::<libc::c_int>() as libc::c_ulong)
                                            .wrapping_mul(8 as libc::c_int as libc::c_ulong),
                                    ) as isize,
                            )
                            >> (c as libc::c_ulong)
                                .wrapping_rem(
                                    (::core::mem::size_of::<libc::c_int>() as libc::c_ulong)
                                        .wrapping_mul(8 as libc::c_int as libc::c_ulong),
                                ) & 1 as libc::c_int as libc::c_uint != 0)
                        && !is_right_quote
                    {
                        current_block = 4476262310586904498;
                    } else {
                        current_block = 3173013908131212616;
                    }
                }
                _ => {}
            }
            match current_block {
                3173013908131212616 => {
                    if elide_outer_quotes {
                        current_block = 7928555609993211441;
                        break 's_25;
                    }
                    escaping = 1 as libc::c_int != 0;
                    if quoting_style as libc::c_uint
                        == shell_always_quoting_style as libc::c_int as libc::c_uint
                        && !pending_shell_escape_end
                    {
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if len < buffersize {
                            *buffer.offset(len as isize) = '$' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        pending_shell_escape_end = 1 as libc::c_int != 0;
                    }
                    if len < buffersize {
                        *buffer.offset(len as isize) = '\\' as i32 as libc::c_char;
                    }
                    len = len.wrapping_add(1);
                    len;
                    current_block = 4476262310586904498;
                }
                _ => {}
            }
            match current_block {
                4476262310586904498 => {
                    if pending_shell_escape_end as libc::c_int != 0 && !escaping {
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        if len < buffersize {
                            *buffer.offset(len as isize) = '\'' as i32 as libc::c_char;
                        }
                        len = len.wrapping_add(1);
                        len;
                        pending_shell_escape_end = 0 as libc::c_int != 0;
                    }
                    if len < buffersize {
                        *buffer.offset(len as isize) = c as libc::c_char;
                    }
                    len = len.wrapping_add(1);
                    len;
                    if !c_and_shell_quote_compat {
                        all_c_and_shell_quote_compat = 0 as libc::c_int != 0;
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
            i;
        }
        if len == 0 as libc::c_int as libc::c_ulong
            && quoting_style as libc::c_uint
                == shell_always_quoting_style as libc::c_int as libc::c_uint
            && elide_outer_quotes as libc::c_int != 0
        {
            current_block = 7928555609993211441;
            break;
        }
        if !(quoting_style as libc::c_uint
            == shell_always_quoting_style as libc::c_int as libc::c_uint
            && !elide_outer_quotes && encountered_single_quote as libc::c_int != 0)
        {
            current_block = 6412618891452676311;
            break;
        }
        if all_c_and_shell_quote_compat {
            return quotearg_buffer_restyled(
                buffer,
                orig_buffersize,
                arg,
                argsize,
                c_quoting_style,
                flags,
                quote_these_too,
                left_quote,
                right_quote,
            )
        } else {
            if !(buffersize == 0 && orig_buffersize != 0) {
                current_block = 6412618891452676311;
                break;
            }
            buffersize = orig_buffersize;
            len = 0 as libc::c_int as size_t;
        }
    }
    match current_block {
        7928555609993211441 => {
            if quoting_style as libc::c_uint
                == shell_always_quoting_style as libc::c_int as libc::c_uint
                && backslash_escapes as libc::c_int != 0
            {
                quoting_style = shell_escape_always_quoting_style;
            }
            return quotearg_buffer_restyled(
                buffer,
                buffersize,
                arg,
                argsize,
                quoting_style,
                flags & !(QA_ELIDE_OUTER_QUOTES as libc::c_int),
                0 as *const libc::c_uint,
                left_quote,
                right_quote,
            );
        }
        _ => {
            if !quote_string.is_null() && !elide_outer_quotes {
                while *quote_string != 0 {
                    if len < buffersize {
                        *buffer.offset(len as isize) = *quote_string;
                    }
                    len = len.wrapping_add(1);
                    len;
                    quote_string = quote_string.offset(1);
                    quote_string;
                }
            }
            if len < buffersize {
                *buffer.offset(len as isize) = '\0' as i32 as libc::c_char;
            }
            return len;
        }
    };
}