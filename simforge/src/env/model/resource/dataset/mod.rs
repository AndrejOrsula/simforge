use super::Resource;

pub mod local;
pub mod online;
pub mod dataset;

pub use dataset::Dataset;
pub use local::LocalDataset;
pub use online::OnlineDataset;
