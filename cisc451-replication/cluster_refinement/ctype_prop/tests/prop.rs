use proptest::proptest;
use proptest::prelude::*;
use libc;


proptest! {
    #[test]
    fn test_equivalence_isalnum(c in -128..512i32) {
        unsafe {
            prop_assert_eq!(
                ctype_prop::before::c_isalnum(c), 
                ctype_prop::after::c_isalnum(c)
            );
        }
    }

    #[test]
    fn test_equivalence_isalpha(c in -128..512i32) {
        unsafe {
            prop_assert_eq!(
                ctype_prop::before::c_isalpha(c), 
                ctype_prop::after::c_isalpha(c)
            );
        }
    }


    #[test]
    fn test_equivalence_isacii(c in -128..512i32){
        unsafe{
            prop_assert_eq!(
                ctype_prop::before::c_isascii(c),
                ctype_prop::after::c_isascii(c)
            );
        }
    }

    #[test]
    fn test_equivalence_isblank(c in -128..512i32){
        unsafe{
            prop_assert_eq!(
                ctype_prop::before::c_isblank(c),
                ctype_prop::after::c_isblank(c)
            );
        }
    }

    #[test]
    fn test_equivalence_iscntrl(c in -128..512i32){
        unsafe{
            prop_assert_eq!(
                ctype_prop::before::c_iscntrl(c),
                ctype_prop::after::c_iscntrl(c)
            );
        }
    }

    #[test]
    fn test_equivalence_isdigit(c in -128..512i32){
        unsafe{
            prop_assert_eq!(
                ctype_prop::before::c_isdigit(c),
                ctype_prop::after::c_isdigit(c)
            );
        }
    }

    #[test]
    fn test_equivalence_isgraph(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_isgraph(c), ctype_prop::after::c_isgraph(c));}
    }

    #[test]
    fn test_equivalence_islower(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_islower(c), ctype_prop::after::c_islower(c));}
    }

    #[test]
    fn test_equivalence_isprint(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_isprint(c), ctype_prop::after::c_isprint(c));}
    }

    #[test]
    fn test_equivalence_ispunct(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_ispunct(c), ctype_prop::after::c_ispunct(c));}
    }

    #[test]
    fn test_equivalence_isspace(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_isspace(c), ctype_prop::after::c_isspace(c));}
    }

    #[test]
    fn test_equivalence_isupper(c in -128..512i32) {
        unsafe{
        prop_assert_eq!(ctype_prop::before::c_isupper(c), ctype_prop::after::c_isupper(c));}
    }

    #[test]
    fn test_equivalence_isxdigit(c in -128..512i32) {
        unsafe {
            prop_assert_eq!(ctype_prop::before::c_isxdigit(c), ctype_prop::after::c_isxdigit(c));
        }
    }

    #[test]
    fn test_equivalence_tolower(c in -128..512i32) {
        unsafe{
            prop_assert_eq!(ctype_prop::before::c_tolower(c), ctype_prop::after::c_tolower(c));
        }
    }

    #[test]
    fn test_equivalence_toupper(c in -128..512i32) {
        unsafe{
            prop_assert_eq!(ctype_prop::before::c_toupper(c), ctype_prop::after::c_toupper(c));
        }
    }

    #[test]
    fn test_equivalence_set_binary_mode(fd in -128..512i32, mode in -128..512i32){

        let fd:libc::c_int = fd as libc::c_int;
        let mode:libc::c_int = mode as libc::c_int;
        unsafe{
            prop_assert_eq!(ctype_prop::before::set_binary_mode(fd,mode),ctype_prop::after::set_binary_mode(fd,mode));
        }
    }


    #[test]
    fn test_equivalence___gl_setmode(fd in -128..512i32, mode in -128..512i32) {
        let fd: libc::c_int = fd as libc::c_int;
        let mode: libc::c_int = mode as libc::c_int;

        unsafe {
            prop_assert_eq!(
                ctype_prop::before::__gl_setmode(fd, mode),
                ctype_prop::after::__gl_setmode(fd, mode));
        }
    }

}