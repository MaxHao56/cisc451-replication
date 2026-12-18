#![allow(unexpected_cfgs)]

pub mod oracle {
    pub mod binary_io {
        include!("../generated/oracle_binary_io.rs");
    }
}

pub mod candidate {
    pub mod binary_io {
        include!("../generated/candidate_binary_io.rs");
    }
}