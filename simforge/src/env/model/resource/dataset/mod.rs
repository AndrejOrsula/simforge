use super::Resource;

pub mod local;
pub mod online;

pub use local::LocalDataset;
pub use online::OnlineDataset;

pub trait Dataset: Resource {}
