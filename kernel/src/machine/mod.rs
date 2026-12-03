mod ibm_pc;

pub mod current {
    #[cfg(target_machine = "ibm_pc")]
    pub use crate::machine::ibm_pc::*;
}