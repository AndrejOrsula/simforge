use crate::{omni, result::Result, OmniverseSysError};
use cpp::cpp;
use std::pin::Pin;

impl omni::kit::IViewport {
    pub fn acquire_interface() -> Result<Pin<Box<Self>>> {
        let app_ptr = unsafe {
            cpp!( [] -> *mut omni::kit::IViewport as "omni::kit::IViewport*" {
                return carb::getFramework()->tryAcquireInterface<omni::kit::IViewport>();
            })
        };
        if app_ptr.is_null() {
            return Err(OmniverseSysError::InitializationError(
                "Failed to acquire IViewport interface. Is the relevant plugin loaded?".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }
}
