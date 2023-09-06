use crate::omni;
use std::{mem::ManuallyDrop, pin::Pin};

impl omni::usd::UsdContext {
    pub fn get_context(name: impl ToString) -> ManuallyDrop<Pin<Box<Self>>> {
        omni::usd::UsdManager::get_context(name)
    }
}
