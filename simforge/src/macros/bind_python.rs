//! Macros that bind common Python functionalities to Rust functions.
//!
//! Note: [deep import] results in a Python module with path enclosed in `[` and `]`
//! to be imported within a single call. This is necessary for certain modules that
//! are exposed only as their full path (commonly due to FFI bindings). For example,
//! `import omni.isaac.kit` works but `from omni.isaac import kit` might fail.

/// Bind a Python callable to a Rust function.
#[macro_export]
macro_rules! bind_python_callable {
    // Callable without arguments: `mod.**.callable() => fn()`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($gil:ident: $(pyo3::)?Python)?) } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+($($gil: pyo3::Python)?) => $vis $fn_name()
        }
    };
    // Callable without arguments: `mod.**.callable() => fn() -> crate::error::Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($gil:ident: $(pyo3::)?Python)?) -> $(crate::error::)?Result<$value:ty> } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $vis $fn_name($($gil: pyo3::Python)?) -> crate::error::Result<$value>
        }
    };
    // [with GIL arg] Callable with keyword arguments: `mod.**.callable() => fn(py: Python, arg: type, ...)
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python$(, $arg:ident: $arg_type:ty)+) } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $vis $fn_name($gil: pyo3::Python$(, $arg: $arg_type)+)
        }
    };
    // Callable with keyword arguments: `mod.**.callable() => fn(arg: type, ...)
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $vis $fn_name($($arg: $arg_type),+)
        }
    };
    // [with GIL arg] Callable with keyword arguments: `mod.**.callable() => fn(py: Python, arg: type, ...) -> crate::error::Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python$(, $arg:ident: $arg_type:ty)+) -> $(crate::error::)?Result<$value:ty> } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $vis $fn_name($gil: pyo3::Python$(, $arg: $arg_type)+) -> crate::error::Result<$value>
        }
    };
    // Callable with keyword arguments: `mod.**.callable() => fn(arg: type, ...) -> crate::error::Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> $(crate::error::)?Result<$value:ty> } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $vis $fn_name($($arg: $arg_type),+) -> crate::error::Result<$value>
        }
    };
    // [deep import, with GIL arg] Callable without arguments: `[mod.submod.**].**.callable($gil:ident: $(pyo3::)?Python) => fn()`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python) } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python) -> crate::error::Result<()> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let callable = module$(.getattr(pyo3::intern!($gil, stringify!($callable)))?)+;
            callable.call0()?;
            Ok(())
        }
    };
    // [deep import] Callable without arguments: `[mod.submod.**].**.callable() => fn()`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() } => {
        $(#[$meta])*
        $vis fn $fn_name() -> crate::error::Result<()> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_callable! {
                        #[inline(always)]
                        [$module]$(.$callable)+() => pub(super) $fn_name(py: pyo3::Python)
                    }
                }
                inner::$fn_name(py)
            })
        }
    };
    // [deep import, with GIL arg] Callable without arguments: `[mod.submod.**].**.callable($gil:ident: $(pyo3::)?Python) => fn() -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python) -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python) -> crate::error::Result<$value> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let callable = module$(.getattr(pyo3::intern!($gil, stringify!($callable)))?)+;
            Ok(callable.call0()?.extract()?)
        }
    };
    // [deep import] Callable without arguments: `[mod.submod.**].**.callable() => fn() -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> crate::error::Result<$value> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_callable! {
                        #[inline(always)]
                        [$module]$(.$callable)+() => pub(super) $fn_name($gil: pyo3::Python) -> crate::error::Result<$value>
                    }
                }
                inner::$fn_name(py)
            })
        }
    };
    // [deep import, with GIL arg] Callable with keyword arguments: `[mod.submod.**].**.callable() => fn(arg: type, ...)
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python$(, $arg:ident: $arg_type:ty)+) } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python$(, $arg: $arg_type)*) -> crate::error::Result<()> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let callable = module$(.getattr(pyo3::intern!($gil, stringify!($callable)))?)+;
            let kwargs = pyo3::types::PyDict::new($gil);
            $(kwargs.set_item(pyo3::intern!($gil, stringify!($arg)), $arg)?;)+
            callable.call((), Some(kwargs))?;
            Ok(())
        }
    };
    // [deep import] Callable with keyword arguments: `[mod.submod.**].**.callable() => fn(arg: type, ...)
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),*) } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),+) -> crate::error::Result<()> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_callable! {
                        #[inline(always)]
                        [$module]$(.$callable)+() => pub(super) $fn_name(py: Python$(, $arg: $arg_type)*)
                    }
                }
                inner::$fn_name(py, $($arg),+)
            })
        }
    };
    // [deep import, with GIL arg] Callable with keyword arguments: `[mod.submod.**].**.callable() => fn(arg: type, ...) -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python$(, $arg:ident: $arg_type:ty)+) -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python$(, $arg: $arg_type),*) -> crate::error::Result<$value> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let callable = module$(.getattr(pyo3::intern!($gil, stringify!($callable)))?)+;
            let kwargs = pyo3::types::PyDict::new($gil);
            $(kwargs.set_item(pyo3::intern!($gil, stringify!($arg)), $arg)?;)+
            Ok(callable.call((), Some(kwargs))?.extract()?)
        }
    };
    // [deep import] Callable with keyword arguments: `[mod.submod.**].**.callable() => fn(arg: type, ...) -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),*) -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),+) -> crate::error::Result<$value> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_callable! {
                        #[inline(always)]
                        [$module]$(.$callable)+() => pub(super) $fn_name(py: Python$(, $arg: $arg_type)*) -> crate::error::Result<$value>
                    }
                }
                inner::$fn_name(py, $($arg),+)
            })
        }
    };
}

/// Bind a Python getter to a Rust function.
#[macro_export]
macro_rules! bind_python_getter {
    // [with GIL arg] Getter `mod.**.attr => fn(py: pyo3::Python) -> crate::error::Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python) -> $(crate::error::)?Result<$value:ty> } => {
        crate::bind_python_getter! {
            $(#[$meta])*
            [$module]$(.$attr)+ => $vis $fn_name($gil: pyo3::Python) -> crate::error::Result<$value>
        }
    };
    // Getter `mod.**.attr => fn() -> crate::error::Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> $(crate::error::)?Result<$value:ty> } => {
        crate::bind_python_getter! {
            $(#[$meta])*
            [$module]$(.$attr)+ => $vis $fn_name() -> crate::error::Result<$value>
        }
    };
    // [deep import, with GIL arg] Getter `[mod.submod.**].**.attr => fn(py: pyo3::Python) -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python) -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python) -> crate::error::Result<$value> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let attr = module$(.getattr(pyo3::intern!($gil, stringify!($attr)))?)+;
            Ok(attr.extract()?)
        }
    };
    // [deep import] Getter `[mod.submod.**].**.attr => fn() -> crate::error::Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> $(crate::error::)?Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> crate::error::Result<$value> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_getter! {
                        #[inline(always)]
                        [$module]$(.$attr)+ => pub(super) $fn_name(py: pyo3::Python) -> crate::error::Result<$value>
                    }
                }
                inner::$fn_name(py)
            })
        }
    };
}

/// Bind a Python setter to a Rust function.
#[macro_export]
macro_rules! bind_python_setter {
    // [with GIL arg] Setter: `mod.**.attr => fn(py: Python, value: type)`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ = $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python, $value:ident: $value_type:ty) } => {
        crate::bind_python_setter! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$attr)+ ] = $vis $fn_name($gil: pyo3::Python, $value: $value_type) }
    };
    // Setter: `mod.**.attr => fn(value: type)`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        crate::bind_python_setter! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$attr)+ ] = $vis $fn_name($value: $value_type) }
    };
    // [deep import, with GIL arg] Setter: `[mod.submod.**].attr => fn(py: Python, value: type)`
    { $(#[$meta:meta])* [$module:expr].$attr:ident = $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python, $value:ident: $value_type:ty) } => {
        crate::bind_python_setter! { @inner end $(#[$meta])* [$module] $attr = $vis $fn_name($gil: pyo3::Python, $value: $value_type) }
    };
    // [deep import] Setter: `[mod.submod.**].attr => fn(value: type)`
    { $(#[$meta:meta])* [$module:expr].$attr:ident = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        crate::bind_python_setter! { @inner end $(#[$meta])* [$module] $attr = $vis $fn_name($value: $value_type) }
    };
    // Everything below are inner matches that enable consistent syntax for the macro above
    { @inner +last $(#[$meta:meta])* $module:ident [ $(.$attr:ident)+ & .$first1:ident$(.$rest1:ident)+ ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$rest1)+ ] = $( $macro_tail )+ }
    };
    { @inner +last $(#[$meta:meta])* $module:ident [ $(.$attr:ident)+ & .$first1:ident ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { @inner -last $(#[$meta])* $module [ $(.$attr)+ & .$first1 ] = $( $macro_tail )+ }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ .$first:ident & .$last1:ident ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { $(#[$meta])* $module.$first $last1 = $( $macro_tail )+ }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ .$first:ident$(.$rest:ident)+ & .$last1:ident ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { @inner -last $(#[$meta])* $module [ .$first | $(.$rest)+ & .$last1 ] = $( $macro_tail )+ }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ $(.$extracted:ident)+ | .$first:ident$(.$rest:ident)+ & .$last1:ident ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { @inner -last $(#[$meta])* $module [ $(.$extracted)+.$first | $(.$rest)+ & .$last1 ] = $( $macro_tail )+ }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ $(.$extracted:ident)+ | .$_:ident & .$last1:ident ] = $( $macro_tail:tt )+ } => {
        crate::bind_python_setter! { @inner end $(#[$meta])* [$module]$(.$extracted)+ $last1 = $( $macro_tail )+ }
    };
    { @inner end $(#[$meta:meta])* [$module:expr]$(.$submodule:ident)* $attr:ident = $vis:vis $fn_name:ident($gil:ident: $(pyo3::)?Python, $value:ident: $value_type:ty) } => {
        $(#[$meta])*
        $vis fn $fn_name($gil: pyo3::Python, $value: $value_type) -> crate::error::Result<()> {
            let module: &pyo3::PyAny = pyo3::types::PyModule::import($gil, pyo3::intern!($gil, stringify!($module)))?;
            let submodule = module$(.getattr(pyo3::intern!($gil, stringify!($submodule)))?)*;
            submodule.setattr(pyo3::intern!($gil, stringify!($attr)), $value)?;
            Ok(())
        }
    };
    { @inner end $(#[$meta:meta])* [$module:expr]$(.$submodule:ident)* $attr:ident = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        $(#[$meta])*
        $vis fn $fn_name($value: $value_type) -> crate::error::Result<()> {
            pyo3::Python::with_gil(|py| {
                mod inner {
                    #[allow(unused_imports)]
                    use super::*;
                    crate::bind_python_setter! {
                        @inner end
                        #[inline(always)]
                        [$module]$(.$submodule)* $attr = pub(super) $fn_name(py: pyo3::Python, $value: $value_type)
                    }
                }
                inner::$fn_name(py, $value)
            })
        }
    };
}

/// Macro that binds common Python functionalities to Rust functions.
/// It is a combination of [`bind_python_callable!`], [`bind_python_getter!`] and [`bind_python_setter!`].
#[macro_export]
macro_rules! bind_python {
    // Callable
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $( $macro_tail:tt )+ } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            $module$(.$callable)+() => $( $macro_tail )+
        }
    };
    // [deep import] Callable
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $( $macro_tail:tt )+ } => {
        crate::bind_python_callable! {
            $(#[$meta])*
            [$module]$(.$callable)+() => $( $macro_tail )+
        }
    };
    // Getter
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ => $( $macro_tail:tt )+ } => {
        crate::bind_python_getter! {
            $(#[$meta])*
            $module$(.$attr)+ => $( $macro_tail )+
        }
    };
    // [deep import] Getter
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $( $macro_tail:tt )+ } => {
        crate::bind_python_getter! {
            $(#[$meta])*
            [$module]$(.$attr)+ => $( $macro_tail )+
        }
    };
    // Setter
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        crate::bind_python_setter! {
            $(#[$meta])*
            $module$(.$attr)+ = $vis $fn_name($value: $value_type)
        }
    };
    // [deep import] Setter
    { $(#[$meta:meta])* [$module:expr].$attr:ident = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        crate::bind_python_setter! {
            $(#[$meta])*
            [$module].$attr = $vis $fn_name($value: $value_type)
        }
    };
    // Combination of multiple bind_python! macros
    { $( $macro_tail:tt )* } => {
        $( crate::bind_python! $macro_tail )*
    };
    [ $( $macro_tail:tt )* ] => {
        $( crate::bind_python! $macro_tail )*
    };
}
