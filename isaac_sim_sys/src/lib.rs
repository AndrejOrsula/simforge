#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

/// Bindings generated via bindgen.
pub mod ffi_bindgen {
    #![allow(non_upper_case_globals)]
    #![allow(non_camel_case_types)]
    #![allow(non_snake_case)]
    include!(concat!(env!("OUT_DIR"), "/bindgen.rs"));

    unsafe impl cxx::ExternType for carb_PluginLoadingDesc {
        type Id = cxx::type_id!("carb::PluginLoadingDesc");
        type Kind = cxx::kind::Trivial;
    }
}

use autocxx::prelude::*;

include_cpp! {
    #include "carb/CarbWindows.h"
    #include "carb/ClientUtils.h"
    #include "carb/Defines.h"
    #include "carb/Error.h"
    #include "carb/FindPlugins.h"
    #include "carb/Format.h"
    #include "carb/Framework.h"
    #include "carb/FrameworkUtils.h"
    #include "carb/IObject.h"
    #include "carb/Interface.h"
    #include "carb/InterfaceUtils.h"
    #include "carb/Memory.h"
    #include "carb/ObjectUtils.h"
    #include "carb/PluginCoreUtils.h"
    #include "carb/PluginInitializers.h"
    #include "carb/PluginUtils.h"
    #include "carb/RString.h"
    #include "carb/RenderingTypes.h"
    #include "carb/SdkVersion.h"
    #include "carb/StartupUtils.h"
    #include "carb/Strong.h"
    #include "carb/Types.h"
    #include "carb/Version.h"

    safety!(unsafe)

    generate!("carb::Framework")
    generate!("carb::getFramework")
    // generate!("carb::PluginDesc")
    // generate!("carb::PluginLoadingDesc")

    // #include "omni/kit/IApp.h"
    // generate!("omni::kit::IApp")
    // generate_ns!("omni::kit")

    // extern_cpp_opaque_type!("carb::PluginLoadingDesc", crate::ffi2::PluginLoadingDesc)
    extern_cpp_type!("carb::PluginLoadingDesc", crate::ffi_bindgen::carb_PluginLoadingDesc)
}

impl Default for ffi::carb::PluginLoadingDesc {
    fn default() -> Self {
        let searchPaths = std::ffi::CString::new("").unwrap();
        let loadedFileWildcards = std::ffi::CString::new("*.plugin").unwrap();
        Self {
            searchPaths: Box::into_raw(Box::new(searchPaths.as_ptr())),
            searchPathCount: 1,
            searchRecursive: false,
            loadedFileWildcards: Box::into_raw(Box::new(loadedFileWildcards.as_ptr())),
            loadedFileWildcardCount: 1,
            reloadableFileWildcards: std::ptr::null(),
            reloadableFileWildcardCount: 0,
            unloadPlugins: false,
            excludedFileWildcards: std::ptr::null(),
            excludedFileWildcardCount: 0,
        }
    }
}

pub fn test() {
    use crate::ffi::carb::{Framework, PluginLoadingDesc};
    use std::cell::UnsafeCell;
    use std::pin::Pin;

    // let mut framework: Pin<Box<Framework>> = unsafe { Box::emplace(ffi::carb::Framework::new()) };
    // let current_framework = unsafe { Box::from_raw(ffi::carb::getFramework()) };
    // framework.set(*current_framework);

    let mut framework = ffi::carb::Framework::new().within_box();

    let mut desc = PluginLoadingDesc::default();
    // Framework::loadPlugins(framework, desc);
    framework.as_mut().loadPlugins(&mut desc);

    todo!();
}
