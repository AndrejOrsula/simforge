use crate::ffi::*;
use std::{mem::ManuallyDrop, pin::Pin};

impl omni::kit::IViewportWindow {
    pub fn get() -> Pin<Box<Self>> {
        let viewport_window_ptr = omni::kit::getDefaultViewportWindow();
        debug_assert!(!viewport_window_ptr.is_null());
        Box::into_pin(unsafe { Box::from_raw(viewport_window_ptr) })
    }
}
