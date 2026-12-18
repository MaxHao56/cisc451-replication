// AUTO GENERATED
use bolero::check;
use head_equiv::{oracle, candidate};

// #[test]
// fn fuzz_binary_io___gl_setmode() {
//     check!().with_type::<(i32, i32)>().for_each(|args| {
//         let args = *args;
//         let a0 = args.0;
//         let a1 = args.1;
//         let o = unsafe { oracle::binary_io::__gl_setmode(a0, a1) };
//         let c = unsafe { candidate::binary_io::__gl_setmode(a0, a1) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_binary_io_set_binary_mode() {
//     check!().with_type::<(i32, i32)>().for_each(|args| {
//         let args = *args;
//         let a0 = args.0;
//         let a1 = args.1;
//         let o = unsafe { oracle::binary_io::set_binary_mode(a0, a1) };
//         let c = unsafe { candidate::binary_io::set_binary_mode(a0, a1) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isalnum() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isalnum(a0) };
//         let c = unsafe { candidate::c_ctype::c_isalnum(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isalpha() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isalpha(a0) };
//         let c = unsafe { candidate::c_ctype::c_isalpha(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isascii() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isascii(a0) };
//         let c = unsafe { candidate::c_ctype::c_isascii(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isblank() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isblank(a0) };
//         let c = unsafe { candidate::c_ctype::c_isblank(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_iscntrl() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_iscntrl(a0) };
//         let c = unsafe { candidate::c_ctype::c_iscntrl(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isdigit() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isdigit(a0) };
//         let c = unsafe { candidate::c_ctype::c_isdigit(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isgraph() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isgraph(a0) };
//         let c = unsafe { candidate::c_ctype::c_isgraph(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_islower() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_islower(a0) };
//         let c = unsafe { candidate::c_ctype::c_islower(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isprint() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isprint(a0) };
//         let c = unsafe { candidate::c_ctype::c_isprint(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_ispunct() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_ispunct(a0) };
//         let c = unsafe { candidate::c_ctype::c_ispunct(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isspace() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isspace(a0) };
//         let c = unsafe { candidate::c_ctype::c_isspace(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isupper() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isupper(a0) };
//         let c = unsafe { candidate::c_ctype::c_isupper(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_isxdigit() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_isxdigit(a0) };
//         let c = unsafe { candidate::c_ctype::c_isxdigit(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_tolower() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_tolower(a0) };
//         let c = unsafe { candidate::c_ctype::c_tolower(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_ctype_c_toupper() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_ctype::c_toupper(a0) };
//         let c = unsafe { candidate::c_ctype::c_toupper(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_c_strcasecmp_c_tolower() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::c_strcasecmp::c_tolower(a0) };
//         let c = unsafe { candidate::c_strcasecmp::c_tolower(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_hard_locale_hard_locale() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::hard_locale::hard_locale(a0) };
//         let c = unsafe { candidate::hard_locale::hard_locale(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_head___gl_setmode() {
//     check!().with_type::<(i32, i32)>().for_each(|args| {
//         let args = *args;
//         let a0 = args.0;
//         let a1 = args.1;
//         let o = unsafe { oracle::head::__gl_setmode(a0, a1) };
//         let c = unsafe { candidate::head::__gl_setmode(a0, a1) };
//         assert_eq!(o, c);
//     });
// }


#[test]
fn fuzz___gl_setmode() {
    check!().with_type::<(i32, i32)>().for_each(|args| {
        let (fd, mode) = *args;

        let o = unsafe { oracle::head::__gl_setmode(fd, mode) };
        let c = candidate::head::__gl_setmode(fd, mode);

        assert_eq!(o, c);
    });
}

#[test]
fn fuzz_set_binary_mode() {
    check!().with_type::<(i32, i32)>().for_each(|args| {
        let (fd, mode) = *args;

        let o = unsafe { oracle::head::set_binary_mode(fd, mode) };
        let c = candidate::head::set_binary_mode(fd, mode);

        assert_eq!(o, c);
    });
}
// #[test]
// fn fuzz_quotearg_c32isprint() {
//     check!().with_type::<i32>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::quotearg::c32isprint(a0) };
//         let c = unsafe { candidate::quotearg::c32isprint(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_quotearg_quoting_options_from_style() {
//     check!().with_type::<quoting_style>().for_each(|arg| {
//         let a0 = *arg;
//         let o = unsafe { oracle::quotearg::quoting_options_from_style(a0) };
//         let c = unsafe { candidate::quotearg::quoting_options_from_style(a0) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_xbinary_io___gl_setmode() {
//     check!().with_type::<(i32, i32)>().for_each(|args| {
//         let args = *args;
//         let a0 = args.0;
//         let a1 = args.1;
//         let o = unsafe { oracle::xbinary_io::__gl_setmode(a0, a1) };
//         let c = unsafe { candidate::xbinary_io::__gl_setmode(a0, a1) };
//         assert_eq!(o, c);
//     });
// }

// #[test]
// fn fuzz_xbinary_io_set_binary_mode() {
//     check!().with_type::<(i32, i32)>().for_each(|args| {
//         let args = *args;
//         let a0 = args.0;
//         let a1 = args.1;
//         let o = unsafe { oracle::xbinary_io::set_binary_mode(a0, a1) };
//         let c = unsafe { candidate::xbinary_io::set_binary_mode(a0, a1) };
//         assert_eq!(o, c);
//     });
// }
