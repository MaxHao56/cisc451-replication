pub fn stdc_leading_zeros_ui(n: u32) -> u32 {
    unsafe { __gl_stdbit_clz(n) as u32 }
}