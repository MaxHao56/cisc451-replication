use bolero::check;
use head_equiv::{candidate, oracle};

#[test]
fn fuzz_set_binary_mode() {
    check!().with_type::<(i32, i32)>().for_each(|args| {
        let (fd, mode) = *args;

        let o = unsafe { oracle::binary_io::set_binary_mode(fd, mode) };
        let c = unsafe { candidate::binary_io::set_binary_mode(fd, mode) };

        assert_eq!(o, c);
    });
}