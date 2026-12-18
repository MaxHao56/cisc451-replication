pub unsafe extern "C" fn banner() {
    printf(b"  ______ _    _ __________________ _____  \n\x00" as *const u8 as
               *const std::os::raw::c_char);
    printf(b" |  ____| |  | |___  /___  /  ____|  __ \\ \n\x00" as *const u8
               as *const std::os::raw::c_char);
    printf(b" | |__  | |  | |  / /   / /| |__  | |__) |\n\x00" as *const u8 as
               *const std::os::raw::c_char);
    printf(b" |  __| | |  | | / /   / / |  __| |  _  / \n\x00" as *const u8 as
               *const std::os::raw::c_char);
    printf(b" | |    | |__| |/ /__ / /__| |____| | \\ \\ \n\x00" as *const u8
               as *const std::os::raw::c_char);
    printf(b" |_|     \\____//_____/_____|______|_|  \\_\\\n\n\x00" as
               *const u8 as *const std::os::raw::c_char);
    printf(b"This program tries each indicator with a lot of options.\n\x00"
               as *const u8 as *const std::os::raw::c_char);
    printf(b"It\'s good for checking for crashes or assertion failures.\n\x00"
               as *const u8 as *const std::os::raw::c_char);
    printf(b"Use with a memory tool to check for memory errors in ti.\n\n\x00"
               as *const u8 as *const std::os::raw::c_char);
}