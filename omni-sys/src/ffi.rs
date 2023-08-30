//! Raw FFI bindings (`bindgen` and `autocxx`).
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use autocxx::prelude::*;
use cpp::cpp;
pub use ffi_cxx::*;

cpp! {{
    // Carb
    #include "carb/BindingsUtils.h"
    // Omni
    #include "omni/kit/IApp.h"

    // Declare this compilation unit as carbonite language bindings
    // Underneath, CARB_GLOBALS macro is also expanded (required)
    CARB_BINDINGS("rust");
}}

#[allow(dead_code)]
pub(crate) mod ffi_bindgen {
    include!(concat!(env!("OUT_DIR"), "/bindgen.rs"));

    unsafe impl cxx::ExternType for carb_PluginLoadingDesc {
        type Id = cxx::type_id!("carb::PluginLoadingDesc");
        type Kind = cxx::kind::Trivial;
    }

    unsafe impl cxx::ExternType for omni_kit_AppDesc {
        type Id = cxx::type_id!("omni::kit::AppDesc");
        type Kind = cxx::kind::Trivial;
    }

    unsafe impl cxx::ExternType for omni_kit_PlatformInfo {
        type Id = cxx::type_id!("omni::kit::PlatformInfo");
        type Kind = cxx::kind::Trivial;
    }

    unsafe impl cxx::ExternType for omni_kit_RunLoop {
        type Id = cxx::type_id!("omni::kit::RunLoop");
        type Kind = cxx::kind::Trivial;
    }
}

include_cpp! {
    // Carb
    #include "carb/BindingsUtils.h"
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
    #include "carb/container/BufferedObject.h"
    #include "carb/container/IntrusiveList.h"
    #include "carb/container/IntrusiveUnorderedMultimap.h"
    #include "carb/container/LocklessQueue.h"
    #include "carb/container/LocklessStack.h"
    #include "carb/container/RHUnorderedMap.h"
    #include "carb/container/RHUnorderedMultimap.h"
    #include "carb/container/RHUnorderedMultiset.h"
    #include "carb/container/RHUnorderedSet.h"
    #include "carb/container/RingBuffer.h"
    #include "carb/container/RobinHoodImpl.h"
    #include "carb/datasource/DataSourceTypes.h"
    #include "carb/datasource/DataSourceUtils.h"
    #include "carb/datasource/IDataSource.h"
    #include "carb/delegate/Delegate.h"
    #include "carb/detail/DeferredLoad.h"
    #include "carb/detail/NoexceptType.h"
    #include "carb/eventdispatcher/EventDispatcherTypes.h"
    #include "carb/eventdispatcher/IEventDispatcher.h"
    #include "carb/events/EventsUtils.h"
    #include "carb/events/IEvents.h"
    #include "carb/filesystem/FindFiles.h"
    #include "carb/filesystem/IFileSystem.h"
    #include "carb/input/IInput.h"
    #include "carb/input/InputProvider.h"
    #include "carb/input/InputTypes.h"
    #include "carb/input/InputUtils.h"
    #include "carb/launcher/ILauncher.h"
    #include "carb/launcher/LauncherUtils.h"
    #include "carb/math/Util.h"
    #include "carb/memory/ArenaAllocator.h"
    #include "carb/memory/IMemoryTracker.h"
    #include "carb/memory/Memory.h"
    #include "carb/memory/MemoryTrackerDefines.h"
    #include "carb/memory/MemoryTrackerReplaceAllocation.h"
    #include "carb/memory/MemoryTrackerTypes.h"
    #include "carb/memory/PooledAllocator.h"
    #include "carb/memory/Util.h"
    #include "carb/messaging/IMessaging.h"
    #include "carb/messaging/MessagingTypes.h"
    #include "carb/process/Util.h"
    #include "carb/scripting/IScripting.h"
    #include "carb/settings/ISettings.h"
    #include "carb/settings/SettingsUtils.h"
    #include "carb/tokens/ITokens.h"
    #include "carb/tokens/TokensUtils.h"
    // Omni
    #include "omni/core/Api.h"
    #include "omni/core/Assert.h"
    #include "omni/core/BuiltIn.h"
    #include "omni/core/IObject.h"
    #include "omni/core/ITypeFactory.h"
    #include "omni/core/Interface.h"
    #include "omni/core/ModuleExports.h"
    #include "omni/core/ModuleInfo.h"
    #include "omni/core/Omni.h"
    #include "omni/core/OmniAttr.h"
    #include "omni/core/OmniInit.h"
    #include "omni/core/Platform.h"
    #include "omni/core/ReplaceCarbAssert.h"
    #include "omni/core/Result.h"
    #include "omni/core/ResultError.h"
    #include "omni/core/TypeId.h"
    #include "omni/core/Types.h"
    #include "omni/core/VariadicMacroUtils.h"
    #include "omni/ext/ExtensionsUtils.h"
    #include "omni/ext/IExt.h"
    #include "omni/ext/IExtensionData.h"
    #include "omni/ext/IExtensionHooks.h"
    #include "omni/ext/IExtensions.h"
    #include "omni/geometry/Geometry.h"
    #include "omni/kit/AssetUtils.h"
    #include "omni/kit/ContentUiTypes.h"
    #include "omni/kit/ContentWindowUtils.h"
    #include "omni/kit/EventSubscribers.h"
    #include "omni/kit/ExtensionWindowTypes.h"
    #include "omni/kit/FilterGroup.h"
    #include "omni/kit/IApp.h"
    #include "omni/kit/IAppMessageBox.h"
    #include "omni/kit/IAppWindow.h"
    #include "omni/kit/IConsole.h"
    #include "omni/kit/IContentUi.h"
    #include "omni/kit/IExtensionWindow.h"
    #include "omni/kit/IFileDialog.h"
    #include "omni/kit/IMinimal.h"
    #include "omni/kit/IRunLoopRunner.h"
    #include "omni/kit/IScriptEditor.h"
    #include "omni/kit/ISearch.h"
    #include "omni/kit/IStageUpdate.h"
    #include "omni/kit/ITagging.h"
    #include "omni/kit/IViewport.h"
    #include "omni/kit/KitTypes.h"
    #include "omni/kit/KitUpdateOrder.h"
    #include "omni/kit/SettingsUtils.h"
    #include "omni/kit/ValueGuard.h"
    #include "omni/kit/ViewportTypes.h"
    #include "omni/kit/ViewportWindowUtils.h"
    #include "omni/kit/Wildcard.h"
    #include "omni/kit/actions/core/Action.h"
    #include "omni/kit/actions/core/IAction.h"
    #include "omni/kit/actions/core/IActionRegistry.h"
    #include "omni/kit/actions/core/LambdaAction.h"
    #include "omni/kit/commands/Command.h"
    #include "omni/kit/commands/ICommand.h"
    #include "omni/kit/commands/ICommandBridge.h"
    #include "omni/kit/usd/layers/ILayers.h"
    #include "omni/kit/usd/layers/ILayersState.h"
    #include "omni/kit/usd/layers/IWorkflowAutoAuthoring.h"
    #include "omni/kit/usd/layers/IWorkflowLiveSyncing.h"
    #include "omni/kit/usd/layers/IWorkflowSpecsLinking.h"
    #include "omni/kit/usd/layers/IWorkflowSpecsLocking.h"
    #include "omni/kit/usd/layers/LayerTypes.h"
    #include "omni/kit/xr/XRBootstrap.h"
    #include "omni/renderer/utils/AssetsManagement.h"
    #include "omni/usd/Api.h"
    // Fabric
    #include "omni/fabric/AttrNameAndType.h"
    #include "omni/fabric/Enums.h"
    #include "omni/fabric/FabricTypes.h"
    #include "omni/fabric/IFabric.h"
    #include "omni/fabric/IFabricInspector.h"
    #include "omni/fabric/IPath.h"
    #include "omni/fabric/IToken.h"
    #include "omni/fabric/IdTypes.h"
    #include "omni/fabric/Ordered_Set.h"
    #include "omni/fabric/PrimChanges.h"
    #include "omni/fabric/RationalTime.h"
    #include "omni/fabric/Type.h"
    #include "omni/fabric/batch/Types.h"
    #include "omni/fabric/batch/View.h"
    #include "omni/gpucompute/GpuCompute.h"

    // Generate unsafe bindings in `ffi_cxx` module
    name!(ffi_cxx)
    safety!(unsafe)

    // Declare types from `ffi_bindgen` module (autocxx cannot generate these)
    extern_cpp_type!("carb::PluginLoadingDesc", crate::ffi::ffi_bindgen::carb_PluginLoadingDesc)
    extern_cpp_type!("omni::kit::AppDesc", crate::ffi::ffi_bindgen::omni_kit_AppDesc)
    extern_cpp_type!("omni::kit::PlatformInfo", crate::ffi::ffi_bindgen::omni_kit_PlatformInfo)
    extern_cpp_type!("omni::kit::RunLoop", crate::ffi::ffi_bindgen::omni_kit_RunLoop)

    // Generate cxx bindings
    generate!("carb::Framework")
    generate!("carb::getFramework")
    generate!("omni::kit::IApp")
    generate!("omni::kit::IAppScripting")
}
