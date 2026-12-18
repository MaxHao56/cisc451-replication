// AUTO GENERATED
use bolero::check;
use head_equiv::{oracle, candidate};

#[test]
fn fuzz_cat_copy_cat() {
    check!().for_each(|| {
        unsafe {
            assert_eq!(oracle::cat::copy_cat(), candidate::cat::copy_cat());
        }
    });
}
