//! Free, trial and Pro.
//!
//! - `manager`: activates, checks and frees a licence. Everything else asks it.
//! - `creem`: the shop that sells licences.
//! - `polar`: the shop that sold them until 2027. Those keys keep working.
//! - `store`: the one licence of this computer, encrypted on disk.
//! - `trial`: the first seven days.

pub mod creem;
pub mod device;
pub mod manager;
pub mod polar;
pub mod store;
pub mod trial;
pub mod types;

pub use device::*;
pub use manager::{Access, LicenseManager};
pub use store::clear_cache;
pub use types::*;
