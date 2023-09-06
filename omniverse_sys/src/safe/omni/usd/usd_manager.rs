use crate::omni;
use cxx::let_cxx_string;
use std::{mem::ManuallyDrop, pin::Pin};

impl omni::usd::UsdManager {
    pub fn get_context(name: impl ToString) -> ManuallyDrop<Pin<Box<omni::usd::UsdContext>>> {
        let mut name = ManuallyDrop::new(name.to_string());
        let_cxx_string!(name_str = name.as_str());
        let context_ptr = omni::usd::UsdManager::getContext(&name_str);
        unsafe { ManuallyDrop::drop(&mut name) };
        ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(context_ptr) }))
    }
}
