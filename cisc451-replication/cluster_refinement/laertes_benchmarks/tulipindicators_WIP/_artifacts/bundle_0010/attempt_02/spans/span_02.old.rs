unsafe fn main_0() -> std::os::raw::c_int {
    printf(b"This program is an example of looping through\n\x00" as *const u8
               as *const std::os::raw::c_char);
    printf(b"each of the available indicators.\n\n\x00" as *const u8 as
               *const std::os::raw::c_char);
    /* Set info to first indicators in array. */
    let mut info: *const ti_indicator_info = ti_indicators.as_mut_ptr();
    /* The last item is all zeros, so we'll stop when we get there. */
    while !(*info).name.is_null() {
        let mut i: std::os::raw::c_int = 0;
        printf(b"%s (%s) has type %d with: %d inputs, %d options, %d outputs.\n\x00"
                   as *const u8 as *const std::os::raw::c_char, (*info).name,
               (*info).full_name, (*info).type_0, (*info).inputs,
               (*info).options, (*info).outputs);
        printf(b"   inputs: \x00" as *const u8 as *const std::os::raw::c_char);
        i = 0 as std::os::raw::c_int;
        while i < (*info).inputs {
            printf(b"%s%s\x00" as *const u8 as *const std::os::raw::c_char,
                   if i != 0 {
                       b", \x00" as *const u8 as *const std::os::raw::c_char
                   } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                   (*info).input_names[i as usize]);
            i += 1
        }
        printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
        printf(b"   options: \x00" as *const u8 as *const std::os::raw::c_char);
        i = 0 as std::os::raw::c_int;
        while i < (*info).options {
            printf(b"%s%s\x00" as *const u8 as *const std::os::raw::c_char,
                   if i != 0 {
                       b", \x00" as *const u8 as *const std::os::raw::c_char
                   } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                   (*info).option_names[i as usize]);
            i += 1
        }
        printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
        printf(b"   outputs: \x00" as *const u8 as *const std::os::raw::c_char);
        i = 0 as std::os::raw::c_int;
        while i < (*info).outputs {
            printf(b"%s%s\x00" as *const u8 as *const std::os::raw::c_char,
                   if i != 0 {
                       b", \x00" as *const u8 as *const std::os::raw::c_char
                   } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                   (*info).output_names[i as usize]);
            i += 1
        }
        printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
        /* Next indicator. */
        printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
        info = info.offset(1)
    }
    return 0 as std::os::raw::c_int;
}