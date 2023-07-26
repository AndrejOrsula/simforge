/// Macro that binds common Python functionalities to Rust functions.
#[macro_export]
macro_rules! bind_python {
    // Function call: `mod.**.callable() => fn()`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident() } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                callable.call0()?;
                Ok(())
            })
        }
    };
    // Function call: `mod.**.callable() => fn() -> Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `mod.**.callable() => fn() -> Result<value, error>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `mod.**.callable() => fn(arg: type, ...)`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                callable.call((), Some(kwargs))?;
                Ok(())
            })
        }
    };
    // Function call: `mod.**.callable() => fn(arg: type, ...) -> Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Function call: `mod.**.callable() => fn(arg: type, ...) -> Result<value, error>`
    { $(#[$meta:meta])* $module:ident$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Attribute getter: `mod.**.attr => fn() -> Result<value>`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute getter: `mod.**.attr => fn() -> Result<value, error>`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute setter (without recursion): `mod.** attr => fn(value: type)`
    { $(#[$meta:meta])* $module:ident$(.$submodule:ident)* $attr:ident = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        $(#[$meta])*
        $vis fn $fn_name($value: $value_type) -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let submodule = module$(.getattr(intern!(py, stringify!($submodule)))?)*;
                submodule.setattr(intern!(py, stringify!($attr)), $value)?;
                Ok(())
            })
        }
    };
    // Attribute setter (with recursion for consistent syntax): `mod.**.attr => fn(value: type)`
    { $(#[$meta:meta])* $module:ident$(.$attr:ident)+ = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$attr)+ ] = $vis $fn_name($value: $value_type) }
    };
    { @inner +last $(#[$meta:meta])* $module:ident [ $(.$attr:ident)+ & .$first1:ident$(.$rest1:ident)+ ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$rest1)+ ] = $vis $fn_name($value: $value_type) }
    };
    { @inner +last $(#[$meta:meta])* $module:ident [ $(.$attr:ident)+ & .$first1:ident ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner -last $(#[$meta])* $module [ $(.$attr)+ & .$first1 ] = $vis $fn_name($value: $value_type) }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ .$first:ident & .$last1:ident ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { $(#[$meta])* $module.$first $last1 = $vis $fn_name($value: $value_type) }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ .$first:ident$(.$rest:ident)+ & .$last1:ident ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner -last $(#[$meta])* $module [ .$first | $(.$rest)+ & .$last1 ] = $vis $fn_name($value: $value_type) }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ $(.$extracted:ident)+ | .$first:ident$(.$rest:ident)+ & .$last1:ident ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner -last $(#[$meta])* $module [ $(.$extracted)+.$first | $(.$rest)+ & .$last1 ] = $vis $fn_name($value: $value_type) }
    };
    { @inner -last $(#[$meta:meta])* $module:ident [ $(.$extracted:ident)+ | .$_:ident & .$last1:ident ] = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { $(#[$meta])* $module$(.$extracted)+ $last1 = $vis $fn_name($value: $value_type) }
    };
    // Function call: `[mod.submod.**].callable() => fn()`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                callable.call0()?;
                Ok(())
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn() -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn() -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...)`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                callable.call((), Some(kwargs))?;
                Ok(())
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...) -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...) -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Attribute getter: `[mod.submod.**].attr => fn() -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute getter: `[mod.submod.**].attr => fn() -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute setter (without recursion): `[mod.submod.**] attr => fn(value: type)`
    { $(#[$meta:meta])* [$module:expr]$(.$submodule:ident)* $attr:ident = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        $(#[$meta])*
        $vis fn $fn_name($value: $value_type) -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let submodule = module$(.getattr(intern!(py, stringify!($submodule)))?)*;
                submodule.setattr(intern!(py, stringify!($attr)), $value)?;
                Ok(())
            })
        }
    };
    // Attribute setter (with recursion for consistent syntax): `[mod.submod.**].attr => fn(value: type)`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$attr)+ ] = $vis $fn_name($value: $value_type) }
    };    // Function call: `[mod.submod.**].callable() => fn()`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                callable.call0()?;
                Ok(())
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn() -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn() -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                Ok(callable.call0()?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...)`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<()> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                callable.call((), Some(kwargs))?;
                Ok(())
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...) -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Function call: `[mod.submod.**].callable() => fn(arg: type, ...) -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$callable:ident)+() => $vis:vis $fn_name:ident($($arg:ident: $arg_type:ty),+) -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name($($arg: $arg_type),*) -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let callable = module$(.getattr(intern!(py, stringify!($callable)))?)+;
                let kwargs = PyDict::new(py);
                $(kwargs.set_item(intern!(py, stringify!($arg)), $arg)?;)+
                Ok(callable.call((), Some(kwargs))?.extract()?)
            })
        }
    };
    // Attribute getter: `[mod.submod.**].attr => fn() -> Result<value>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> Result<$value> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute getter: `[mod.submod.**].attr => fn() -> Result<value, error>`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ => $vis:vis $fn_name:ident() -> Result<$value:ty, $error:ty> } => {
        $(#[$meta])*
        $vis fn $fn_name() -> std::result::Result<$value, $error> {
            Python::with_gil(|py| {
                let module: &PyAny = PyModule::import(py, intern!(py, stringify!($module)))?;
                let attr = module$(.getattr(intern!(py, stringify!($attr)))?)+;
                Ok(attr.extract()?)
            })
        }
    };
    // Attribute setter (with recursion for consistent syntax): `[mod.submod.**].attr => fn(value: type)`
    { $(#[$meta:meta])* [$module:expr]$(.$attr:ident)+ = $vis:vis $fn_name:ident($value:ident: $value_type:ty) } => {
        bind_python! { @inner +last $(#[$meta])* $module [ $(.$attr)+ & $(.$attr)+ ] = $vis $fn_name($value: $value_type) }
    };
}

/// Macro that combines multiple `bind_python!` macros into one.
#[macro_export]
macro_rules! bind_python_multi {
    { $( $macro:tt )* } => {
        $( bind_python! $macro )*
    };
}
