unsafe extern "C" fn strict_posix2() -> bool {
    let posix_ver = posix2_version();
    (200112..200809).contains(&posix_ver)
}