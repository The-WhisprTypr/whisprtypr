//! Free, trial and Pro.
//!
//! - `manager`: activates, checks and frees a licence. Everything else asks it.
//! - `creem`: the shop that sells licences.
//! - `store`: the one licence of this computer, encrypted on disk.
//! - `trial`: the first seven days.

pub mod creem;
pub mod device;
pub mod manager;
pub mod store;
pub mod trial;
pub mod types;

pub use device::*;
pub use manager::{Access, LicenseManager};
pub use store::clear_cache;
pub use types::*;
