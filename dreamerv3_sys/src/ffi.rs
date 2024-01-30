///
#[allow(
    clippy::all,
    clippy::nursery,
    clippy::pedantic,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused
)]
mod dreamerv3 {
    ///
    #[repr(transparent)]
    pub struct Agent(::pyo3::PyAny);
    ::pyo3::pyobject_native_type_named!(Agent);
    ::pyo3::pyobject_native_type_info!(
        Agent,
        ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
        ::std::option::Option::Some("dreamerv3.jaxagent.Agent")
    );
    ::pyo3::pyobject_native_type_extract!(Agent);
    #[automatically_derived]
    impl Agent {
        ///
        pub fn new<'py>(
            py: ::pyo3::marker::Python<'py>,
            args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
            kwargs: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py Self> {
            let __internal_args = args;
            py.import(::pyo3::intern!(py, "dreamerv3"))?
                .getattr(::pyo3::intern!(py, "Agent"))?
                .call1(__internal_args)?
                .extract()
        }
        ///Call self as a function.
        pub fn call<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
            kwargs: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = args;
            self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                .extract()
        }
        ///Getter for the `configs` attribute
        pub fn configs<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
            self.getattr(::pyo3::intern!(py, "configs"))?.extract()
        }
        ///Setter for the `configs` attribute
        pub fn set_configs<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<()> {
            self.setattr(::pyo3::intern!(py, "configs"), value)?;
            Ok(())
        }
        ///
        pub fn dataset<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            generator: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "generator"), generator)?;
            self.call_method(
                ::pyo3::intern!(py, "dataset"),
                __internal_args,
                Some(__internal_kwargs),
            )?
            .extract()
        }
        ///Getter for the `inner` attribute
        pub fn inner<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyType> {
            self.getattr(::pyo3::intern!(py, "inner"))?.extract()
        }
        ///Setter for the `inner` attribute
        pub fn set_inner<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyType,
        ) -> ::pyo3::PyResult<()> {
            self.setattr(::pyo3::intern!(py, "inner"), value)?;
            Ok(())
        }
        ///
        pub fn load<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            state: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
            self.call_method(
                ::pyo3::intern!(py, "load"),
                __internal_args,
                Some(__internal_kwargs),
            )?
            .extract()
        }
        ///
        pub fn policy<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            obs: &'py ::pyo3::types::PyAny,
            state: &'py ::pyo3::types::PyAny,
            mode: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
            self.call_method(
                ::pyo3::intern!(py, "policy"),
                __internal_args,
                Some(__internal_kwargs),
            )?
            .extract()
        }
        ///
        pub fn report<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            data: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
            self.call_method(
                ::pyo3::intern!(py, "report"),
                __internal_args,
                Some(__internal_kwargs),
            )?
            .extract()
        }
        ///
        pub fn save<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            self.call_method0(::pyo3::intern!(py, "save"))?.extract()
        }
        ///
        pub fn sync<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            self.call_method0(::pyo3::intern!(py, "sync"))?.extract()
        }
        ///
        pub fn train<'py>(
            &'py self,
            py: ::pyo3::marker::Python<'py>,
            data: &'py ::pyo3::types::PyAny,
            state: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
            self.call_method(
                ::pyo3::intern!(py, "train"),
                __internal_args,
                Some(__internal_kwargs),
            )?
            .extract()
        }
    }
    ///
    pub mod agent {
        ///
        #[repr(transparent)]
        pub struct Agent(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Agent);
        ::pyo3::pyobject_native_type_info!(
            Agent,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxagent.Agent")
        );
        ::pyo3::pyobject_native_type_extract!(Agent);
        #[automatically_derived]
        impl Agent {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxagent"))?
                    .getattr(::pyo3::intern!(py, "Wrapper.<locals>.Agent"))?
                    .call1(__internal_args)?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///Getter for the `configs` attribute
            pub fn configs<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                self.getattr(::pyo3::intern!(py, "configs"))?.extract()
            }
            ///Setter for the `configs` attribute
            pub fn set_configs<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "configs"), value)?;
                Ok(())
            }
            ///
            pub fn dataset<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                generator: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "generator"), generator)?;
                self.call_method(
                    ::pyo3::intern!(py, "dataset"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `inner` attribute
            pub fn inner<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyType> {
                self.getattr(::pyo3::intern!(py, "inner"))?.extract()
            }
            ///Setter for the `inner` attribute
            pub fn set_inner<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyType,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "inner"), value)?;
                Ok(())
            }
            ///
            pub fn load<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "load"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                obs: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
                mode: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn save<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "save"))?.extract()
            }
            ///
            pub fn sync<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "sync"))?.extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct CheckTypesFilter(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(CheckTypesFilter);
        ::pyo3::pyobject_native_type_info!(
            CheckTypesFilter,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.agent.CheckTypesFilter")
        );
        ::pyo3::pyobject_native_type_extract!(CheckTypesFilter);
        #[automatically_derived]
        impl CheckTypesFilter {
            /**
            Initialize a filter.

            Initialize with the name of the logger which, together with its
            children, will have its events allowed through the filter. If no
            name is specified, allow every event.
            */
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                    .getattr(::pyo3::intern!(py, "CheckTypesFilter"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///
            pub fn filter<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                record: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "record"), record)?;
                self.call_method(
                    ::pyo3::intern!(py, "filter"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct ImagActorCritic(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(ImagActorCritic);
        ::pyo3::pyobject_native_type_info!(
            ImagActorCritic,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.agent.ImagActorCritic")
        );
        ::pyo3::pyobject_native_type_extract!(ImagActorCritic);
        #[automatically_derived]
        impl ImagActorCritic {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                critics: &'py ::pyo3::types::PyAny,
                scales: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "critics"), critics)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "scales"), scales)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                    .getattr(::pyo3::intern!(py, "ImagActorCritic"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                batch_size: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                traj: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "traj"), traj)?;
                self.call_method(
                    ::pyo3::intern!(py, "loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                state: &'py ::pyo3::types::PyAny,
                carry: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "carry"), carry)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                imagine: &'py ::pyo3::types::PyAny,
                start: &'py ::pyo3::types::PyAny,
                context: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "imagine"), imagine)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "context"), context)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct VFunction(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(VFunction);
        ::pyo3::pyobject_native_type_info!(
            VFunction,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.agent.VFunction")
        );
        ::pyo3::pyobject_native_type_extract!(VFunction);
        #[automatically_derived]
        impl VFunction {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                rewfn: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "rewfn"), rewfn)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                    .getattr(::pyo3::intern!(py, "VFunction"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                traj: &'py ::pyo3::types::PyAny,
                target: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "traj"), traj)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "target"), target)?;
                self.call_method(
                    ::pyo3::intern!(py, "loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn score<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                traj: &'py ::pyo3::types::PyAny,
                actor: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "traj"), traj)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "actor"), actor)?;
                self.call_method(
                    ::pyo3::intern!(py, "score"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                traj: &'py ::pyo3::types::PyAny,
                actor: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "traj"), traj)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "actor"), actor)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct WorldModel(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(WorldModel);
        ::pyo3::pyobject_native_type_info!(
            WorldModel,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.agent.WorldModel")
        );
        ::pyo3::pyobject_native_type_extract!(WorldModel);
        #[automatically_derived]
        impl WorldModel {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                obs_space: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "obs_space"), obs_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                    .getattr(::pyo3::intern!(py, "WorldModel"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn imagine<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                policy: &'py ::pyo3::types::PyAny,
                start: &'py ::pyo3::types::PyAny,
                horizon: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "horizon"), horizon)?;
                self.call_method(
                    ::pyo3::intern!(py, "imagine"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                batch_size: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        pub use super::behaviors;
        pub use super::jaxagent;
        pub use super::jaxutils;
        ///Getter for the `logger` attribute
        pub fn logger<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                .getattr(::pyo3::intern!(py, "logger"))?
                .extract()
        }
        ///Setter for the `logger` attribute
        pub fn set_logger<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                .setattr(::pyo3::intern!(py, "logger"), value)?;
            Ok(())
        }
        pub use super::nets;
        pub use super::ninjax as nj;
        ///
        pub fn sg<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.agent"))?
                .call_method(
                    ::pyo3::intern!(py, "<lambda>"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    ///
    pub mod behaviors {
        ///
        #[repr(transparent)]
        pub struct Explore(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Explore);
        ::pyo3::pyobject_native_type_info!(
            Explore,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.behaviors.Explore")
        );
        ::pyo3::pyobject_native_type_extract!(Explore);
        #[automatically_derived]
        impl Explore {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                wm: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "wm"), wm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.behaviors"))?
                    .getattr(::pyo3::intern!(py, "Explore"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `REWARDS` attribute
            pub fn REWARDS<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                self.getattr(::pyo3::intern!(py, "REWARDS"))?.extract()
            }
            ///Setter for the `REWARDS` attribute
            pub fn set_REWARDS<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "REWARDS"), value)?;
                Ok(())
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                batch_size: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                latent: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "latent"), latent)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                imagine: &'py ::pyo3::types::PyAny,
                start: &'py ::pyo3::types::PyAny,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "imagine"), imagine)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Greedy(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Greedy);
        ::pyo3::pyobject_native_type_info!(
            Greedy,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.behaviors.Greedy")
        );
        ::pyo3::pyobject_native_type_extract!(Greedy);
        #[automatically_derived]
        impl Greedy {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                wm: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "wm"), wm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.behaviors"))?
                    .getattr(::pyo3::intern!(py, "Greedy"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                batch_size: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                latent: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "latent"), latent)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                imagine: &'py ::pyo3::types::PyAny,
                start: &'py ::pyo3::types::PyAny,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "imagine"), imagine)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Random(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Random);
        ::pyo3::pyobject_native_type_info!(
            Random,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.behaviors.Random")
        );
        ::pyo3::pyobject_native_type_extract!(Random);
        #[automatically_derived]
        impl Random {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                wm: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "wm"), wm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.behaviors"))?
                    .getattr(::pyo3::intern!(py, "Random"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                batch_size: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                latent: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "latent"), latent)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                imagine: &'py ::pyo3::types::PyAny,
                start: &'py ::pyo3::types::PyAny,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "imagine"), imagine)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        pub use super::agent;
        pub use super::expl;
        pub use super::jaxutils;
        pub use super::ninjax as nj;
    }
    ///Getter for the `configs` attribute
    pub fn configs<'py>(
        py: ::pyo3::marker::Python<'py>,
    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
        py.import(::pyo3::intern!(py, "dreamerv3"))?
            .getattr(::pyo3::intern!(py, "configs"))?
            .extract()
    }
    ///Setter for the `configs` attribute
    pub fn set_configs<'py>(
        py: ::pyo3::marker::Python<'py>,
        value: &'py ::pyo3::types::PyDict,
    ) -> ::pyo3::PyResult<()> {
        py.import(::pyo3::intern!(py, "dreamerv3"))?
            .setattr(::pyo3::intern!(py, "configs"), value)?;
        Ok(())
    }
    ///
    pub mod embodied {
        pub use policy_eval_driver::PolicyEvalDriver;
        pub mod policy_eval_driver {
            ///
            #[repr(transparent)]
            pub struct PolicyEvalDriver(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(PolicyEvalDriver);
            ::pyo3::pyobject_native_type_info!(
                PolicyEvalDriver,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some(
                    "dreamerv3.embodied.core.policy_eval_driver.PolicyEvalDriver"
                )
            );
            ::pyo3::pyobject_native_type_extract!(PolicyEvalDriver);
            #[automatically_derived]
            impl PolicyEvalDriver {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    agent: &'py ::pyo3::types::PyAny,
                    // obs_key: &'py ::pyo3::types::PyAny,
                    // act_key: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                    // __internal_kwargs.set_item(::pyo3::intern!(py, "obs_key"), obs_key)?;
                    // __internal_kwargs.set_item(::pyo3::intern!(py, "act_key"), act_key)?;
                    py.import(::pyo3::intern!(
                        py,
                        "dreamerv3.embodied.core.policy_eval_driver"
                    ))?
                    .getattr(::pyo3::intern!(py, "PolicyEvalDriver"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///
                pub fn infer<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    self.call_method(
                        ::pyo3::intern!(py, "infer"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn reset<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                }
            }
        }
        ///
        pub mod envs {
            pub use self::from_gymnasium::FromGymnasium;
            ///
            pub mod from_gymnasium {
                ///
                #[repr(transparent)]
                pub struct FromGymnasium(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(FromGymnasium);
                ::pyo3::pyobject_native_type_info!(
                    FromGymnasium,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.envs.from_gymnasium.FromGymnasium"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(FromGymnasium);
                #[automatically_derived]
                impl FromGymnasium {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        obs_key: &str,
                        act_key: &str,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = kwargs;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "obs_key"), obs_key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "act_key"), act_key)?;
                        py.import(::pyo3::intern!(
                            py,
                            "dreamerv3.embodied.envs.from_gymnasium"
                        ))?
                        .getattr(::pyo3::intern!(py, "FromGymnasium"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    pub fn reset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///Getter for the `info` attribute
                    pub fn info<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "info"))?.extract()
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn render<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "render"))?.extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }

            pub use self::from_gymnasium_parallel::FromGymnasiumParallel;
            ///
            pub mod from_gymnasium_parallel {
                ///
                #[repr(transparent)]
                pub struct FromGymnasiumParallel(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(FromGymnasiumParallel);
                ::pyo3::pyobject_native_type_info!(
                    FromGymnasiumParallel,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.envs.from_gymnasium_parallel.FromGymnasiumParallel"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(FromGymnasiumParallel);
                #[automatically_derived]
                impl FromGymnasiumParallel {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        obs_key: &str,
                        act_key: &str,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = kwargs;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "obs_key"), obs_key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "act_key"), act_key)?;
                        py.import(::pyo3::intern!(
                            py,
                            "dreamerv3.embodied.envs.from_gymnasium_parallel"
                        ))?
                        .getattr(::pyo3::intern!(py, "FromGymnasiumParallel"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    pub fn reset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///Getter for the `info` attribute
                    pub fn info<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "info"))?.extract()
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn render<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "render"))?.extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
        }

        pub use self::core::distr::BatchServer;
        pub use self::core::logger::AsyncOutput;
        pub use self::core::worker::BlockingWorker;
        ///Getter for the `CONVERSION` attribute
        pub fn CONVERSION<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
            py.import(::pyo3::intern!(py, "dreamerv3.embodied"))?
                .getattr(::pyo3::intern!(py, "CONVERSION"))?
                .extract()
        }
        ///Setter for the `CONVERSION` attribute
        pub fn set_CONVERSION<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.embodied"))?
                .setattr(::pyo3::intern!(py, "CONVERSION"), value)?;
            Ok(())
        }
        pub use self::core::counter::Counter;
        pub use self::core::distr::Client;
        pub use self::core::distr::Process;
        pub use self::core::distr::Server;
        pub use self::core::distr::Thread;
        pub use self::core::driver::Driver;
        pub use self::core::flags::Flags;
        pub use self::core::logger::JSONLOutput;
        pub use self::core::logger::Logger;
        pub use self::core::logger::MLFlowOutput;
        pub use self::core::logger::TensorBoardOutput;
        pub use self::core::logger::TerminalOutput;
        pub use self::core::logger::WandBOutput;
        pub use self::core::metrics::Metrics;
        pub use self::core::parallel::Parallel;
        pub use self::core::path::GFilePath;
        pub use self::core::path::LocalPath;
        pub use self::core::path::Path;
        pub use self::core::random::RandomAgent;
        pub use self::core::space::Space;
        pub use self::core::timer::Timer;
        pub use self::core::worker::Future;
        pub use self::core::worker::Message;
        pub use self::core::worker::ProcessPipeWorker;
        pub use self::core::worker::ProcessWorker;
        pub use self::core::worker::ThreadWorker;
        pub use self::core::worker::Worker;
        ///
        pub mod base {
            ///
            #[repr(transparent)]
            pub struct Agent(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Agent);
            ::pyo3::pyobject_native_type_info!(
                Agent,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.base.Agent")
            );
            ::pyo3::pyobject_native_type_extract!(Agent);
            #[automatically_derived]
            impl Agent {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    obs_space: &'py ::pyo3::types::PyAny,
                    act_space: &'py ::pyo3::types::PyAny,
                    step: &'py ::pyo3::types::PyAny,
                    config: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs_space"), obs_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.base"))?
                        .getattr(::pyo3::intern!(py, "Agent"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///Getter for the `configs` attribute
                pub fn configs<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                    self.getattr(::pyo3::intern!(py, "configs"))?.extract()
                }
                ///Setter for the `configs` attribute
                pub fn set_configs<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "configs"), value)?;
                    Ok(())
                }
                ///
                pub fn dataset<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    generator_fn: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "generator_fn"), generator_fn)?;
                    self.call_method(
                        ::pyo3::intern!(py, "dataset"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn load<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    data: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                    self.call_method(
                        ::pyo3::intern!(py, "load"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn policy<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    state: &'py ::pyo3::types::PyAny,
                    mode: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                    self.call_method(
                        ::pyo3::intern!(py, "policy"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn report<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    data: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                    self.call_method(
                        ::pyo3::intern!(py, "report"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn save<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "save"))?.extract()
                }
                ///
                pub fn sync<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "sync"))?.extract()
                }
                ///
                pub fn train<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    data: &'py ::pyo3::types::PyAny,
                    state: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                    self.call_method(
                        ::pyo3::intern!(py, "train"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            ///
            #[repr(transparent)]
            pub struct Env(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Env);
            ::pyo3::pyobject_native_type_info!(
                Env,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.base.Env")
            );
            ::pyo3::pyobject_native_type_extract!(Env);
            #[automatically_derived]
            impl Env {
                ///Initialize self.  See help(type(self)) for accurate signature.
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = args;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.base"))?
                        .getattr(::pyo3::intern!(py, "Env"))?
                        .call1(__internal_args)?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///Getter for the `act_space` attribute
                pub fn act_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                }
                ///
                pub fn close<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                }
                ///Getter for the `obs_space` attribute
                pub fn obs_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                }
                ///
                pub fn render<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "render"))?.extract()
                }
                ///
                pub fn step<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    action: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                    self.call_method(
                        ::pyo3::intern!(py, "step"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            ///
            #[repr(transparent)]
            pub struct Replay(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Replay);
            ::pyo3::pyobject_native_type_info!(
                Replay,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.base.Replay")
            );
            ::pyo3::pyobject_native_type_extract!(Replay);
            #[automatically_derived]
            impl Replay {
                ///Initialize self.  See help(type(self)) for accurate signature.
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = args;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.base"))?
                        .getattr(::pyo3::intern!(py, "Replay"))?
                        .call1(__internal_args)?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///
                pub fn add<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    transition: &'py ::pyo3::types::PyAny,
                    worker: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "transition"), transition)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                    self.call_method(
                        ::pyo3::intern!(py, "add"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn add_traj<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    trajectory: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "trajectory"), trajectory)?;
                    self.call_method(
                        ::pyo3::intern!(py, "add_traj"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn dataset<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "dataset"))?.extract()
                }
                ///
                pub fn load<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    data: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                    self.call_method(
                        ::pyo3::intern!(py, "load"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn prioritize<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    keys: &'py ::pyo3::types::PyAny,
                    priorities: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "priorities"), priorities)?;
                    self.call_method(
                        ::pyo3::intern!(py, "prioritize"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn save<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "save"))?.extract()
                }
                ///Getter for the `stats` attribute
                pub fn stats<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "stats"))?.extract()
                }
            }
            ///
            #[repr(transparent)]
            pub struct Wrapper(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Wrapper);
            ::pyo3::pyobject_native_type_info!(
                Wrapper,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.base.Wrapper")
            );
            ::pyo3::pyobject_native_type_extract!(Wrapper);
            #[automatically_derived]
            impl Wrapper {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    env: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.base"))?
                        .getattr(::pyo3::intern!(py, "Wrapper"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
            }
        }
        ///
        pub mod basics {
            ///Getter for the `CONVERSION` attribute
            pub fn CONVERSION<'py>(
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .getattr(::pyo3::intern!(py, "CONVERSION"))?
                    .extract()
            }
            ///Setter for the `CONVERSION` attribute
            pub fn set_CONVERSION<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .setattr(::pyo3::intern!(py, "CONVERSION"), value)?;
                Ok(())
            }
            ///Getter for the `console` attribute
            pub fn console<'py>(
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .getattr(::pyo3::intern!(py, "console"))?
                    .extract()
            }
            ///Setter for the `console` attribute
            pub fn set_console<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .setattr(::pyo3::intern!(py, "console"), value)?;
                Ok(())
            }
            ///
            pub fn convert<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "convert"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///
            pub fn format_<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "format_"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///
            pub fn pack<'py>(
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "pack"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///
            pub fn print_<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
                color: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "color"), color)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "print_"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///
            pub fn treemap<'py>(
                py: ::pyo3::marker::Python<'py>,
                r#fn: &'py ::pyo3::types::PyAny,
                trees: &'py ::pyo3::types::PyTuple,
                isleaf: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = trees;
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "isleaf"), isleaf)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "treemap"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///
            pub fn unpack<'py>(
                py: ::pyo3::marker::Python<'py>,
                buffer: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "buffer"), buffer)?;
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.basics"))?
                    .call_method(
                        ::pyo3::intern!(py, "unpack"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
        }
        ///
        pub mod extracted_batch {
            ///
            #[repr(transparent)]
            pub struct ExtractedBatchEnv(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(ExtractedBatchEnv);
            ::pyo3::pyobject_native_type_info!(
                ExtractedBatchEnv,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some(
                    "dreamerv3.embodied.core.extracted_batch.ExtractedBatchEnv"
                )
            );
            ::pyo3::pyobject_native_type_extract!(ExtractedBatchEnv);
            #[automatically_derived]
            impl ExtractedBatchEnv {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    env: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    py.import(::pyo3::intern!(
                        py,
                        "dreamerv3.embodied.core.extracted_batch"
                    ))?
                    .getattr(::pyo3::intern!(py, "ExtractedBatchEnv"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///Getter for the `act_space` attribute
                pub fn act_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                }
                ///
                pub fn close<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                }
                ///Getter for the `obs_space` attribute
                pub fn obs_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                }
                ///
                pub fn render<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "render"))?.extract()
                }
                ///
                pub fn reset<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                }
                ///
                pub fn step<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    action: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                    self.call_method(
                        ::pyo3::intern!(py, "step"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            pub use super::base;
        }
        ///

        pub mod batch {
            ///
            #[repr(transparent)]
            pub struct BatchEnv(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(BatchEnv);
            ::pyo3::pyobject_native_type_info!(
                BatchEnv,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.batch.BatchEnv")
            );
            ::pyo3::pyobject_native_type_extract!(BatchEnv);
            #[automatically_derived]
            impl BatchEnv {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    envs: &'py ::pyo3::types::PyList,
                    parallel: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "envs"), envs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "parallel"), parallel)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.batch"))?
                        .getattr(::pyo3::intern!(py, "BatchEnv"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }

                ///
                pub fn reset<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                }
                ///Getter for the `act_space` attribute
                pub fn act_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                }
                ///
                pub fn close<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                }
                ///Getter for the `obs_space` attribute
                pub fn obs_space<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                }
                ///
                pub fn render<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "render"))?.extract()
                }
                ///
                pub fn step<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    action: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                    self.call_method(
                        ::pyo3::intern!(py, "step"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            pub use super::base;
        }
        ///
        pub mod batcher {
            ///
            #[repr(transparent)]
            pub struct Batcher(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Batcher);
            ::pyo3::pyobject_native_type_info!(
                Batcher,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.batcher.Batcher")
            );
            ::pyo3::pyobject_native_type_extract!(Batcher);
            #[automatically_derived]
            impl Batcher {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    sources: &'py ::pyo3::types::PyAny,
                    workers: &'py ::pyo3::types::PyAny,
                    postprocess: &'py ::pyo3::types::PyAny,
                    prefetch_source: &'py ::pyo3::types::PyAny,
                    prefetch_batch: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "sources"), sources)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "workers"), workers)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "postprocess"), postprocess)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "prefetch_source"), prefetch_source)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "prefetch_batch"), prefetch_batch)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.batcher"))?
                        .getattr(::pyo3::intern!(py, "Batcher"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                }
                ///
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "__call__"))?
                        .extract()
                }
                ///
                pub fn close<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                }
            }
        }
        ///
        pub mod checkpoint {
            ///
            #[repr(transparent)]
            pub struct Checkpoint(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Checkpoint);
            ::pyo3::pyobject_native_type_info!(
                Checkpoint,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.checkpoint.Checkpoint")
            );
            ::pyo3::pyobject_native_type_extract!(Checkpoint);
            #[automatically_derived]
            impl Checkpoint {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    filename: &std::path::Path,
                    log: bool,
                    parallel: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "log"), log)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "parallel"), parallel)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.checkpoint"))?
                        .getattr(::pyo3::intern!(py, "Checkpoint"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///
                pub fn exists<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    filename: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                    self.call_method(
                        ::pyo3::intern!(py, "exists"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn load<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    keys: &'py ::pyo3::types::PyList,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
                    self.call_method(
                        ::pyo3::intern!(py, "load"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn load_or_save<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "load_or_save"))?
                        .extract()
                }
                ///
                pub fn save<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    filename: &'py ::pyo3::types::PyAny,
                    keys: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
                    self.call_method(
                        ::pyo3::intern!(py, "save"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            pub use super::basics;
        }
        ///
        pub mod config {
            ///
            #[repr(transparent)]
            pub struct Config(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Config);
            ::pyo3::pyobject_native_type_info!(
                Config,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("dreamerv3.embodied.core.config.Config")
            );
            ::pyo3::pyobject_native_type_extract!(Config);
            #[automatically_derived]
            impl Config {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = args;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.config"))?
                        .getattr(::pyo3::intern!(py, "Config"))?
                        .call1(__internal_args)?
                        .extract()
                }
                ///Call self as a function.
                pub fn call<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                        .extract()
                }
                ///Getter for the `IS_PATTERN` attribute
                pub fn IS_PATTERN<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "IS_PATTERN"))?.extract()
                }
                ///Setter for the `IS_PATTERN` attribute
                pub fn set_IS_PATTERN<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "IS_PATTERN"), value)?;
                    Ok(())
                }
                ///Getter for the `SEP` attribute
                pub fn SEP<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<::std::string::String> {
                    self.getattr(::pyo3::intern!(py, "SEP"))?.extract()
                }
                ///Setter for the `SEP` attribute
                pub fn set_SEP<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &str,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "SEP"), value)?;
                    Ok(())
                }
                ///Getter for the `clear` attribute
                pub fn clear<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "clear"))?.extract()
                }
                ///Setter for the `clear` attribute
                pub fn set_clear<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "clear"), value)?;
                    Ok(())
                }
                ///Getter for the `copy` attribute
                pub fn copy<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "copy"))?.extract()
                }
                ///Setter for the `copy` attribute
                pub fn set_copy<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "copy"), value)?;
                    Ok(())
                }
                ///Getter for the `flat` attribute
                pub fn flat<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "flat"))?.extract()
                }
                ///Getter for the `get` attribute
                pub fn get<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "get"))?.extract()
                }
                ///Setter for the `get` attribute
                pub fn set_get<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "get"), value)?;
                    Ok(())
                }
                ///Getter for the `items` attribute
                pub fn items<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "items"))?.extract()
                }
                ///Setter for the `items` attribute
                pub fn set_items<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "items"), value)?;
                    Ok(())
                }
                ///Getter for the `keys` attribute
                pub fn keys<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "keys"))?.extract()
                }
                ///Setter for the `keys` attribute
                pub fn set_keys<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "keys"), value)?;
                    Ok(())
                }
                ///
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    filename: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.config"))?
                        .getattr(::pyo3::intern!(py, "Config"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///Getter for the `pop` attribute
                pub fn pop<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "pop"))?.extract()
                }
                ///Setter for the `pop` attribute
                pub fn set_pop<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "pop"), value)?;
                    Ok(())
                }
                ///Getter for the `popitem` attribute
                pub fn popitem<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "popitem"))?.extract()
                }
                ///Setter for the `popitem` attribute
                pub fn set_popitem<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "popitem"), value)?;
                    Ok(())
                }
                ///
                pub fn save<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    filename: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                    self.call_method(
                        ::pyo3::intern!(py, "save"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///Getter for the `setdefault` attribute
                pub fn setdefault<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "setdefault"))?.extract()
                }
                ///Setter for the `setdefault` attribute
                pub fn set_setdefault<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "setdefault"), value)?;
                    Ok(())
                }
                ///
                pub fn update<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = args;
                    self.call_method1(::pyo3::intern!(py, "update"), __internal_args)?
                        .extract()
                }
                ///Getter for the `values` attribute
                pub fn values<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "values"))?.extract()
                }
                ///Setter for the `values` attribute
                pub fn set_values<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "values"), value)?;
                    Ok(())
                }
            }
        }
        ///Getter for the `console` attribute
        pub fn console<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.embodied"))?
                .getattr(::pyo3::intern!(py, "console"))?
                .extract()
        }
        ///Setter for the `console` attribute
        pub fn set_console<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.embodied"))?
                .setattr(::pyo3::intern!(py, "console"), value)?;
            Ok(())
        }
        ///
        pub mod core {
            pub use self::distr::BatchServer;
            pub use self::logger::AsyncOutput;
            pub use self::worker::BlockingWorker;
            ///Getter for the `CONVERSION` attribute
            pub fn CONVERSION<'py>(
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core"))?
                    .getattr(::pyo3::intern!(py, "CONVERSION"))?
                    .extract()
            }
            ///Setter for the `CONVERSION` attribute
            pub fn set_CONVERSION<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core"))?
                    .setattr(::pyo3::intern!(py, "CONVERSION"), value)?;
                Ok(())
            }
            pub use self::counter::Counter;
            pub use self::distr::Client;
            pub use self::distr::Process;
            pub use self::distr::Server;
            pub use self::distr::Thread;
            pub use self::driver::Driver;
            pub use self::flags::Flags;
            pub use self::logger::JSONLOutput;
            pub use self::logger::Logger;
            pub use self::logger::MLFlowOutput;
            pub use self::logger::TensorBoardOutput;
            pub use self::logger::TerminalOutput;
            pub use self::logger::WandBOutput;
            pub use self::metrics::Metrics;
            pub use self::parallel::Parallel;
            pub use self::path::GFilePath;
            pub use self::path::LocalPath;
            pub use self::path::Path;
            pub use self::random::RandomAgent;
            pub use self::space::Space;
            pub use self::timer::Timer;
            pub use self::worker::Future;
            pub use self::worker::Message;
            pub use self::worker::ProcessPipeWorker;
            pub use self::worker::ProcessWorker;
            pub use self::worker::ThreadWorker;
            pub use self::worker::Worker;
            ///Getter for the `console` attribute
            pub fn console<'py>(
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core"))?
                    .getattr(::pyo3::intern!(py, "console"))?
                    .extract()
            }
            ///Setter for the `console` attribute
            pub fn set_console<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "dreamerv3.embodied.core"))?
                    .setattr(::pyo3::intern!(py, "console"), value)?;
                Ok(())
            }
            ///
            pub mod counter {
                ///
                #[repr(transparent)]
                pub struct Counter(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Counter);
                ::pyo3::pyobject_native_type_info!(
                    Counter,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.counter.Counter")
                );
                ::pyo3::pyobject_native_type_extract!(Counter);
                #[automatically_derived]
                impl Counter {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        initial: i64,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "initial"), initial)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.counter"))?
                            .getattr(::pyo3::intern!(py, "Counter"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn increment<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        amount: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "amount"), amount)?;
                        self.call_method(
                            ::pyo3::intern!(py, "increment"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "save"))?.extract()
                    }
                }
            }
            ///
            pub mod distr {
                ///
                #[repr(transparent)]
                pub struct BatchServer(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(BatchServer);
                ::pyo3::pyobject_native_type_info!(
                    BatchServer,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.distr.BatchServer")
                );
                ::pyo3::pyobject_native_type_extract!(BatchServer);
                #[automatically_derived]
                impl BatchServer {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        address: &'py ::pyo3::types::PyAny,
                        batch: &'py ::pyo3::types::PyAny,
                        function: &'py ::pyo3::types::PyAny,
                        ipv6: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "address"), address)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "batch"), batch)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "function"), function)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ipv6"), ipv6)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.distr"))?
                            .getattr(::pyo3::intern!(py, "BatchServer"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn run<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "run"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Client(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Client);
                ::pyo3::pyobject_native_type_info!(
                    Client,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.distr.Client")
                );
                ::pyo3::pyobject_native_type_extract!(Client);
                #[automatically_derived]
                impl Client {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        address: &'py ::pyo3::types::PyAny,
                        timeout_ms: &'py ::pyo3::types::PyAny,
                        ipv6: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "address"), address)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "timeout_ms"), timeout_ms)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ipv6"), ipv6)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.distr"))?
                            .getattr(::pyo3::intern!(py, "Client"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        data: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Process(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Process);
                ::pyo3::pyobject_native_type_info!(
                    Process,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.distr.Process")
                );
                ::pyo3::pyobject_native_type_extract!(Process);
                #[automatically_derived]
                impl Process {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        name: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = args;
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.distr"))?
                            .getattr(::pyo3::intern!(py, "Process"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `exitcode` attribute
                    pub fn exitcode<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "exitcode"))?.extract()
                    }
                    ///Getter for the `initializers` attribute
                    pub fn initializers<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<Vec<&'py ::pyo3::types::PyAny>> {
                        self.getattr(::pyo3::intern!(py, "initializers"))?.extract()
                    }
                    ///Setter for the `initializers` attribute
                    pub fn set_initializers<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &[&'py ::pyo3::types::PyAny],
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "initializers"), value)?;
                        Ok(())
                    }
                    ///Getter for the `lock` attribute
                    pub fn lock<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "lock"))?.extract()
                    }
                    ///Setter for the `lock` attribute
                    pub fn set_lock<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "lock"), value)?;
                        Ok(())
                    }
                    ///Getter for the `name` attribute
                    pub fn name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "name"))?.extract()
                    }
                    ///
                    pub fn start<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "start"))?.extract()
                    }
                    ///
                    pub fn terminate<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "terminate"))?
                            .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Server(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Server);
                ::pyo3::pyobject_native_type_info!(
                    Server,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.distr.Server")
                );
                ::pyo3::pyobject_native_type_extract!(Server);
                #[automatically_derived]
                impl Server {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        address: &'py ::pyo3::types::PyAny,
                        function: &'py ::pyo3::types::PyAny,
                        ipv6: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "address"), address)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "function"), function)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ipv6"), ipv6)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.distr"))?
                            .getattr(::pyo3::intern!(py, "Server"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn run<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "run"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Thread(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Thread);
                ::pyo3::pyobject_native_type_info!(
                    Thread,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.distr.Thread")
                );
                ::pyo3::pyobject_native_type_extract!(Thread);
                #[automatically_derived]
                impl Thread {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        name: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = args;
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.distr"))?
                            .getattr(::pyo3::intern!(py, "Thread"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    /**A boolean value indicating whether this thread is a daemon thread.

                    This must be set before start() is called, otherwise RuntimeError is
                    raised. Its initial value is inherited from the creating thread; the
                    main thread is not a daemon thread and therefore all threads created in
                    the main thread default to daemon = False.

                    The entire Python program exits when only daemon threads are left.

                    */
                    pub fn daemon<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "daemon"))?.extract()
                    }
                    ///Setter for the `daemon` attribute
                    pub fn set_daemon<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "daemon"), value)?;
                        Ok(())
                    }
                    /**Thread identifier of this thread or None if it has not been started.

                    This is a nonzero integer. See the get_ident() function. Thread
                    identifiers may be recycled when a thread exits and another thread is
                    created. The identifier is available even after the thread has exited.

                    */
                    pub fn ident<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "ident"))?.extract()
                    }
                    ///Getter for the `lock` attribute
                    pub fn lock<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py super::when::Clock> {
                        self.getattr(::pyo3::intern!(py, "lock"))?.extract()
                    }
                    ///Setter for the `lock` attribute
                    pub fn set_lock<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py super::when::Clock,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "lock"), value)?;
                        Ok(())
                    }
                    /**A string used for identification purposes only.

                    It has no semantics. Multiple threads may be given the same name. The
                    initial name is set by the constructor.

                    */
                    pub fn name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "name"))?.extract()
                    }
                    ///Setter for the `name` attribute
                    pub fn set_name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "name"), value)?;
                        Ok(())
                    }
                    /**Native integral thread ID of this thread, or None if it has not been started.

                    This is a non-negative integer. See the get_native_id() function.
                    This represents the Thread ID as reported by the kernel.

                    */
                    pub fn native_id<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "native_id"))?.extract()
                    }
                    ///
                    pub fn terminate<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "terminate"))?
                            .extract()
                    }
                }
                ///
                pub mod run {
                    pub mod eval_only {
                        ///
                        pub fn eval_only<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            env: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "eval_only"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::eval_only::eval_only;
                    pub mod parallel {
                        ///
                        pub fn parallel<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            replay: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            make_env: &'py ::pyo3::types::PyAny,
                            num_envs: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "replay"), replay)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "make_env"), make_env)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "num_envs"), num_envs)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "parallel"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::parallel::parallel;
                    pub mod train {
                        ///
                        pub fn train<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            env: &'py ::pyo3::types::PyAny,
                            replay: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "replay"), replay)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "train"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::train::train;
                    pub mod train_eval {
                        ///
                        pub fn train_eval<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            train_env: &'py ::pyo3::types::PyAny,
                            eval_env: &'py ::pyo3::types::PyAny,
                            train_replay: &'py ::pyo3::types::PyAny,
                            eval_replay: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "train_env"), train_env)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "eval_env"), eval_env)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "train_replay"), train_replay)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "eval_replay"), eval_replay)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "train_eval"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::train_eval::train_eval;
                    pub mod train_holdout {
                        ///
                        pub fn train_holdout<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            env: &'py ::pyo3::types::PyAny,
                            train_replay: &'py ::pyo3::types::PyAny,
                            eval_replay: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "train_replay"), train_replay)?;
                            __internal_kwargs
                                .set_item(::pyo3::intern!(py, "eval_replay"), eval_replay)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "train_holdout"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::train_holdout::train_holdout;
                    pub mod train_save {
                        ///
                        pub fn train_save<'py>(
                            py: ::pyo3::marker::Python<'py>,
                            agent: &'py ::pyo3::types::PyAny,
                            env: &'py ::pyo3::types::PyAny,
                            replay: &'py ::pyo3::types::PyAny,
                            logger: &'py ::pyo3::types::PyAny,
                            args: &'py ::pyo3::types::PyAny,
                        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                            let __internal_args = ();
                            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                            __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "replay"), replay)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "logger"), logger)?;
                            __internal_kwargs.set_item(::pyo3::intern!(py, "args"), args)?;
                            py.import(::pyo3::intern!(py, "dreamerv3.embodied.run"))?
                                .call_method(
                                    ::pyo3::intern!(py, "train_save"),
                                    __internal_args,
                                    Some(__internal_kwargs),
                                )?
                                .extract()
                        }
                    }
                    pub use self::train_save::train_save;
                }
            }
            ///
            pub mod driver {
                ///
                #[repr(transparent)]
                pub struct Driver(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Driver);
                ::pyo3::pyobject_native_type_info!(
                    Driver,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.driver.Driver")
                );
                ::pyo3::pyobject_native_type_extract!(Driver);
                #[automatically_derived]
                impl Driver {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = kwargs;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.driver"))?
                            .getattr(::pyo3::intern!(py, "Driver"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        policy: &'py ::pyo3::types::PyAny,
                        steps: u64,
                        episodes: u64,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "steps"), steps)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "episodes"), episodes)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn infer_eval<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        agent: &'py ::pyo3::types::PyAny,
                        obs: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "agent"), agent)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                        self.call_method(
                            ::pyo3::intern!(py, "infer_eval"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///

                    ///
                    pub fn on_episode<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        callback: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                        self.call_method(
                            ::pyo3::intern!(py, "on_episode"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn on_step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        callback: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                        self.call_method(
                            ::pyo3::intern!(py, "on_step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn reset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                    }
                }
            }
            ///
            pub mod flags {
                ///
                #[repr(transparent)]
                pub struct Flags(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Flags);
                ::pyo3::pyobject_native_type_info!(
                    Flags,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.flags.Flags")
                );
                ::pyo3::pyobject_native_type_extract!(Flags);
                #[automatically_derived]
                impl Flags {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = args;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.flags"))?
                            .getattr(::pyo3::intern!(py, "Flags"))?
                            .call1(__internal_args)?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn parse<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        argv: &'py ::pyo3::types::PyAny,
                        help_exists: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "argv"), argv)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "help_exists"), help_exists)?;
                        self.call_method(
                            ::pyo3::intern!(py, "parse"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn parse_known<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        argv: &'py ::pyo3::types::PyAny,
                        help_exists: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "argv"), argv)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "help_exists"), help_exists)?;
                        self.call_method(
                            ::pyo3::intern!(py, "parse_known"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            ///
            pub mod logger {
                ///
                #[repr(transparent)]
                pub struct AsyncOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(AsyncOutput);
                ::pyo3::pyobject_native_type_info!(
                    AsyncOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.AsyncOutput")
                );
                ::pyo3::pyobject_native_type_extract!(AsyncOutput);
                #[automatically_derived]
                impl AsyncOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        callback: &'py ::pyo3::types::PyAny,
                        parallel: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "parallel"), parallel)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "AsyncOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct JSONLOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(JSONLOutput);
                ::pyo3::pyobject_native_type_info!(
                    JSONLOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.JSONLOutput")
                );
                ::pyo3::pyobject_native_type_extract!(JSONLOutput);
                #[automatically_derived]
                impl JSONLOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        logdir: &'py ::pyo3::types::PyAny,
                        filename: &'py ::pyo3::types::PyAny,
                        pattern: &'py ::pyo3::types::PyAny,
                        parallel: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "logdir"), logdir)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "parallel"), parallel)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "JSONLOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Logger(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Logger);
                ::pyo3::pyobject_native_type_info!(
                    Logger,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.Logger")
                );
                ::pyo3::pyobject_native_type_extract!(Logger);
                #[automatically_derived]
                impl Logger {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        outputs: &'py ::pyo3::types::PyAny,
                        multiplier: u64,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "outputs"), outputs)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "multiplier"), multiplier)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "Logger"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mapping: &'py ::pyo3::types::PyAny,
                        prefix: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prefix"), prefix)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn image<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        name: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "image"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn scalar<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        name: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "scalar"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn video<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        name: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "video"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn write<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        fps: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fps"), fps)?;
                        self.call_method(
                            ::pyo3::intern!(py, "write"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct MLFlowOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(MLFlowOutput);
                ::pyo3::pyobject_native_type_info!(
                    MLFlowOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.MLFlowOutput")
                );
                ::pyo3::pyobject_native_type_extract!(MLFlowOutput);
                #[automatically_derived]
                impl MLFlowOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        run_name: &'py ::pyo3::types::PyAny,
                        resume_id: &'py ::pyo3::types::PyAny,
                        config: &'py ::pyo3::types::PyAny,
                        prefix: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "run_name"), run_name)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "resume_id"), resume_id)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prefix"), prefix)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "MLFlowOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct TensorBoardOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(TensorBoardOutput);
                ::pyo3::pyobject_native_type_info!(
                    TensorBoardOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.TensorBoardOutput")
                );
                ::pyo3::pyobject_native_type_extract!(TensorBoardOutput);
                #[automatically_derived]
                impl TensorBoardOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        logdir: &'py ::pyo3::types::PyAny,
                        fps: u64,
                        maxsize: u64,
                        parallel: bool,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "logdir"), logdir)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fps"), fps)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "maxsize"), maxsize)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "parallel"), parallel)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "TensorBoardOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct TerminalOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(TerminalOutput);
                ::pyo3::pyobject_native_type_info!(
                    TerminalOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.TerminalOutput")
                );
                ::pyo3::pyobject_native_type_extract!(TerminalOutput);
                #[automatically_derived]
                impl TerminalOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        pattern: &'py ::pyo3::types::PyAny,
                        name: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "TerminalOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct WandBOutput(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(WandBOutput);
                ::pyo3::pyobject_native_type_info!(
                    WandBOutput,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.logger.WandBOutput")
                );
                ::pyo3::pyobject_native_type_extract!(WandBOutput);
                #[automatically_derived]
                impl WandBOutput {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        pattern: &'py ::pyo3::types::PyAny,
                        logdir: &'py ::pyo3::types::PyAny,
                        config: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "logdir"), logdir)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.logger"))?
                            .getattr(::pyo3::intern!(py, "WandBOutput"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        summaries: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "summaries"), summaries)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                pub use super::path;
            }
            ///
            pub mod metrics {
                ///
                #[repr(transparent)]
                pub struct Metrics(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Metrics);
                ::pyo3::pyobject_native_type_info!(
                    Metrics,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.metrics.Metrics")
                );
                ::pyo3::pyobject_native_type_extract!(Metrics);
                #[automatically_derived]
                impl Metrics {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.metrics"))?
                            .getattr(::pyo3::intern!(py, "Metrics"))?
                            .call0()?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mapping: &'py ::pyo3::types::PyAny,
                        prefix: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prefix"), prefix)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn image<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        key: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "image"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn reset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                    }
                    ///
                    pub fn result<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        reset: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "reset"), reset)?;
                        self.call_method(
                            ::pyo3::intern!(py, "result"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn scalar<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        key: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "scalar"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn video<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        key: &'py ::pyo3::types::PyAny,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        self.call_method(
                            ::pyo3::intern!(py, "video"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            ///
            pub mod parallel {
                ///An enumeration.
                #[repr(transparent)]
                pub struct Message(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Message);
                ::pyo3::pyobject_native_type_info!(
                    Message,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.parallel.Message")
                );
                ::pyo3::pyobject_native_type_extract!(Message);
                #[automatically_derived]
                impl Message {
                    ///Initialize self.  See help(type(self)) for accurate signature.
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = args;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.parallel"))?
                            .getattr(::pyo3::intern!(py, "Message"))?
                            .call1(__internal_args)?
                            .extract()
                    }
                    /**
                    Either returns an existing member, or creates a new enum class.

                    This method is used both when an enum class is given a value to match
                    to an enumeration member (i.e. Color(3)) and for the functional API
                    (i.e. Color = Enum('Color', names='RED GREEN BLUE')).

                    When used for the functional API:

                    `value` will be the name of the new class.

                    `names` should be either a string of white-space/comma delimited names
                    (values will start at `start`), or an iterator/mapping of name, value pairs.

                    `module` should be set to the module this class is being created in;
                    if it is not set, an attempt to find that module will be made, but if
                    it fails the class will not be picklable.

                    `qualname` should be set to the actual location this class can be found
                    at in its module; by default it is set to the global scope.  If this is
                    not correct, unpickling will fail in some circumstances.

                    `type`, if set, will be mixed in as the first base class.
                    */
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                        names: &'py ::pyo3::types::PyAny,
                        module: &'py ::pyo3::types::PyAny,
                        qualname: &'py ::pyo3::types::PyAny,
                        r#type: &'py ::pyo3::types::PyAny,
                        start: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "names"), names)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "module"), module)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "qualname"), qualname)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "type"), r#type)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `CALL` attribute
                    pub fn CALL<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "CALL"))?.extract()
                    }
                    ///Setter for the `CALL` attribute
                    pub fn set_CALL<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "CALL"), value)?;
                        Ok(())
                    }
                    ///Getter for the `CALLABLE` attribute
                    pub fn CALLABLE<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "CALLABLE"))?.extract()
                    }
                    ///Setter for the `CALLABLE` attribute
                    pub fn set_CALLABLE<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "CALLABLE"), value)?;
                        Ok(())
                    }
                    ///Getter for the `READ` attribute
                    pub fn READ<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "READ"))?.extract()
                    }
                    ///Setter for the `READ` attribute
                    pub fn set_READ<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "READ"), value)?;
                        Ok(())
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Parallel(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Parallel);
                ::pyo3::pyobject_native_type_info!(
                    Parallel,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.parallel.Parallel")
                );
                ::pyo3::pyobject_native_type_extract!(Parallel);
                #[automatically_derived]
                impl Parallel {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        ctor: &'py ::pyo3::types::PyAny,
                        strategy: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "strategy"), strategy)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.parallel"))?
                            .getattr(::pyo3::intern!(py, "Parallel"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                }
                pub use super::worker;
            }
            ///
            pub mod path {
                ///
                #[repr(transparent)]
                pub struct GFilePath(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(GFilePath);
                ::pyo3::pyobject_native_type_info!(
                    GFilePath,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.path.GFilePath")
                );
                ::pyo3::pyobject_native_type_extract!(GFilePath);
                #[automatically_derived]
                impl GFilePath {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        path: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.path"))?
                            .getattr(::pyo3::intern!(py, "GFilePath"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn absolute<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "absolute"))?
                            .extract()
                    }
                    ///
                    pub fn copy<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "copy"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn exists<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "exists"))?.extract()
                    }
                    ///Getter for the `filesystems` attribute
                    pub fn filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<Vec<&'py ::pyo3::types::PyAny>> {
                        self.getattr(::pyo3::intern!(py, "filesystems"))?.extract()
                    }
                    ///Setter for the `filesystems` attribute
                    pub fn set_filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &[&'py ::pyo3::types::PyAny],
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "filesystems"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn glob<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        pattern: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        self.call_method(
                            ::pyo3::intern!(py, "glob"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn isdir<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isdir"))?.extract()
                    }
                    ///
                    pub fn isfile<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isfile"))?.extract()
                    }
                    ///
                    pub fn mkdirs<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "mkdirs"))?.extract()
                    }
                    ///
                    pub fn r#move<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "move"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `name` attribute
                    pub fn name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "name"))?.extract()
                    }
                    ///
                    pub fn open<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "open"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `parent` attribute
                    pub fn parent<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "parent"))?.extract()
                    }
                    ///
                    pub fn read<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "read"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "remove"))?.extract()
                    }
                    ///
                    pub fn rmtree<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "rmtree"))?.extract()
                    }
                    ///Getter for the `stem` attribute
                    pub fn stem<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stem"))?.extract()
                    }
                    ///Getter for the `suffix` attribute
                    pub fn suffix<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "suffix"))?.extract()
                    }
                    ///
                    pub fn write<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        content: &'py ::pyo3::types::PyAny,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "content"), content)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "write"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct LocalPath(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(LocalPath);
                ::pyo3::pyobject_native_type_info!(
                    LocalPath,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.path.LocalPath")
                );
                ::pyo3::pyobject_native_type_extract!(LocalPath);
                #[automatically_derived]
                impl LocalPath {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        path: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.path"))?
                            .getattr(::pyo3::intern!(py, "LocalPath"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn absolute<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "absolute"))?
                            .extract()
                    }
                    ///
                    pub fn copy<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "copy"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn exists<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "exists"))?.extract()
                    }
                    ///Getter for the `filesystems` attribute
                    pub fn filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<Vec<&'py ::pyo3::types::PyAny>> {
                        self.getattr(::pyo3::intern!(py, "filesystems"))?.extract()
                    }
                    ///Setter for the `filesystems` attribute
                    pub fn set_filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &[&'py ::pyo3::types::PyAny],
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "filesystems"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn glob<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        pattern: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        self.call_method(
                            ::pyo3::intern!(py, "glob"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn isdir<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isdir"))?.extract()
                    }
                    ///
                    pub fn isfile<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isfile"))?.extract()
                    }
                    ///
                    pub fn mkdirs<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "mkdirs"))?.extract()
                    }
                    ///
                    pub fn r#move<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "move"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `name` attribute
                    pub fn name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "name"))?.extract()
                    }
                    ///
                    pub fn open<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "open"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `parent` attribute
                    pub fn parent<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "parent"))?.extract()
                    }
                    ///
                    pub fn read<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "read"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "remove"))?.extract()
                    }
                    ///
                    pub fn rmtree<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "rmtree"))?.extract()
                    }
                    ///Getter for the `stem` attribute
                    pub fn stem<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stem"))?.extract()
                    }
                    ///Getter for the `suffix` attribute
                    pub fn suffix<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "suffix"))?.extract()
                    }
                    ///
                    pub fn write<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        content: &'py ::pyo3::types::PyAny,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "content"), content)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "write"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Path(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Path);
                ::pyo3::pyobject_native_type_info!(
                    Path,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.path.Path")
                );
                ::pyo3::pyobject_native_type_extract!(Path);
                #[automatically_derived]
                impl Path {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        path: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.path"))?
                            .getattr(::pyo3::intern!(py, "Path"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn absolute<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "absolute"))?
                            .extract()
                    }
                    ///
                    pub fn copy<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "copy"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn exists<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "exists"))?.extract()
                    }
                    ///Getter for the `filesystems` attribute
                    pub fn filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<Vec<&'py ::pyo3::types::PyAny>> {
                        self.getattr(::pyo3::intern!(py, "filesystems"))?.extract()
                    }
                    ///Setter for the `filesystems` attribute
                    pub fn set_filesystems<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &[&'py ::pyo3::types::PyAny],
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "filesystems"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn glob<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        pattern: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                        self.call_method(
                            ::pyo3::intern!(py, "glob"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn isdir<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isdir"))?.extract()
                    }
                    ///
                    pub fn isfile<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "isfile"))?.extract()
                    }
                    ///
                    pub fn mkdirs<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "mkdirs"))?.extract()
                    }
                    ///
                    pub fn r#move<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        dest: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dest"), dest)?;
                        self.call_method(
                            ::pyo3::intern!(py, "move"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `name` attribute
                    pub fn name<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "name"))?.extract()
                    }
                    ///
                    pub fn open<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "open"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `parent` attribute
                    pub fn parent<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "parent"))?.extract()
                    }
                    ///
                    pub fn read<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "read"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "remove"))?.extract()
                    }
                    ///
                    pub fn rmtree<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "rmtree"))?.extract()
                    }
                    ///Getter for the `stem` attribute
                    pub fn stem<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stem"))?.extract()
                    }
                    ///Getter for the `suffix` attribute
                    pub fn suffix<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "suffix"))?.extract()
                    }
                    ///
                    pub fn write<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        content: &'py ::pyo3::types::PyAny,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "content"), content)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "write"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            ///
            pub mod random {
                ///
                #[repr(transparent)]
                pub struct RandomAgent(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(RandomAgent);
                ::pyo3::pyobject_native_type_info!(
                    RandomAgent,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.random.RandomAgent")
                );
                ::pyo3::pyobject_native_type_extract!(RandomAgent);
                #[automatically_derived]
                impl RandomAgent {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        act_space: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.random"))?
                            .getattr(::pyo3::intern!(py, "RandomAgent"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn policy<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        obs: &'py ::pyo3::types::PyAny,
                        state: &'py ::pyo3::types::PyAny,
                        mode: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                        self.call_method(
                            ::pyo3::intern!(py, "policy"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            pub use self::distr::run;
            ///
            pub mod space {
                ///
                #[repr(transparent)]
                pub struct Space(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Space);
                ::pyo3::pyobject_native_type_info!(
                    Space,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.space.Space")
                );
                ::pyo3::pyobject_native_type_extract!(Space);
                #[automatically_derived]
                impl Space {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        dtype: &'py ::pyo3::types::PyAny,
                        shape: &'py ::pyo3::types::PyAny,
                        low: &'py ::pyo3::types::PyAny,
                        high: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "dtype"), dtype)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "low"), low)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "high"), high)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.space"))?
                            .getattr(::pyo3::intern!(py, "Space"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `discrete` attribute
                    pub fn discrete<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "discrete"))?.extract()
                    }
                    ///Getter for the `dtype` attribute
                    pub fn dtype<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "dtype"))?.extract()
                    }
                    ///Getter for the `high` attribute
                    pub fn high<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "high"))?.extract()
                    }
                    ///Getter for the `low` attribute
                    pub fn low<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "low"))?.extract()
                    }
                    ///
                    pub fn sample<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "sample"))?.extract()
                    }
                    ///Getter for the `shape` attribute
                    pub fn shape<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "shape"))?.extract()
                    }
                }
            }
            ///
            // pub mod space {
            //     ///
            //     #[repr(transparent)]
            //     pub struct Space(::pyo3::PyAny);
            //     ::pyo3::pyobject_native_type_named!(Space);
            //     ::pyo3::pyobject_native_type_info!(
            //         Space,
            //         ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            //         ::std::option::Option::Some("dreamerv3.embodied.core.space.Space")
            //     );
            //     ::pyo3::pyobject_native_type_extract!(Space);
            //     #[automatically_derived]
            //     impl Space {
            //         ///
            //         pub fn new<'py>(
            //             py: ::pyo3::marker::Python<'py>,
            //             dtype: &'py ::pyo3::types::PyAny,
            //             shape: &'py ::pyo3::types::PyAny,
            //             low: &'py ::pyo3::types::PyAny,
            //             high: &'py ::pyo3::types::PyAny,
            //         ) -> ::pyo3::PyResult<&'py Self> {
            //             let __internal_args = ();
            //             let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            //             __internal_kwargs.set_item(::pyo3::intern!(py, "dtype"), dtype)?;
            //             __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
            //             __internal_kwargs.set_item(::pyo3::intern!(py, "low"), low)?;
            //             __internal_kwargs.set_item(::pyo3::intern!(py, "high"), high)?;
            //             py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.space"))?
            //                 .getattr(::pyo3::intern!(py, "Space"))?
            //                 .call(__internal_args, Some(__internal_kwargs))?
            //                 .extract()
            //         }
            //         ///Call self as a function.
            //         pub fn call<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //             args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
            //             kwargs: &'py ::pyo3::types::PyDict,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             let __internal_args = args;
            //             self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
            //                 .extract()
            //         }
            //         ///Getter for the `discrete` attribute
            //         pub fn discrete<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.getattr(::pyo3::intern!(py, "discrete"))?.extract()
            //         }
            //         ///Getter for the `dtype` attribute
            //         pub fn dtype<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.getattr(::pyo3::intern!(py, "dtype"))?.extract()
            //         }
            //         ///Getter for the `high` attribute
            //         pub fn high<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.getattr(::pyo3::intern!(py, "high"))?.extract()
            //         }
            //         ///Getter for the `low` attribute
            //         pub fn low<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.getattr(::pyo3::intern!(py, "low"))?.extract()
            //         }
            //         ///
            //         pub fn sample<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.call_method0(::pyo3::intern!(py, "sample"))?.extract()
            //         }
            //         ///Getter for the `shape` attribute
            //         pub fn shape<'py>(
            //             &'py self,
            //             py: ::pyo3::marker::Python<'py>,
            //         ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            //             self.getattr(::pyo3::intern!(py, "shape"))?.extract()
            //         }
            //     }
            // }
            ///
            pub mod timer {
                ///
                #[repr(transparent)]
                pub struct Timer(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Timer);
                ::pyo3::pyobject_native_type_info!(
                    Timer,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.timer.Timer")
                );
                ::pyo3::pyobject_native_type_extract!(Timer);
                #[automatically_derived]
                impl Timer {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        columns: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "columns"), columns)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.timer"))?
                            .getattr(::pyo3::intern!(py, "Timer"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn reset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "reset"))?.extract()
                    }
                    ///
                    pub fn scope<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        name: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        self.call_method(
                            ::pyo3::intern!(py, "scope"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn stats<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        reset: &'py ::pyo3::types::PyAny,
                        log: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "reset"), reset)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "log"), log)?;
                        self.call_method(
                            ::pyo3::intern!(py, "stats"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn wrap<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        name: &'py ::pyo3::types::PyAny,
                        obj: &'py ::pyo3::types::PyAny,
                        methods: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "obj"), obj)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "methods"), methods)?;
                        self.call_method(
                            ::pyo3::intern!(py, "wrap"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            ///
            pub mod when {
                ///
                #[repr(transparent)]
                pub struct Clock(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Clock);
                ::pyo3::pyobject_native_type_info!(
                    Clock,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.when.Clock")
                );
                ::pyo3::pyobject_native_type_extract!(Clock);
                #[automatically_derived]
                impl Clock {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        every: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "every"), every)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.when"))?
                            .getattr(::pyo3::intern!(py, "Clock"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Every(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Every);
                ::pyo3::pyobject_native_type_info!(
                    Every,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.when.Every")
                );
                ::pyo3::pyobject_native_type_extract!(Every);
                #[automatically_derived]
                impl Every {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        every: &'py ::pyo3::types::PyAny,
                        initial: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "every"), every)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "initial"), initial)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.when"))?
                            .getattr(::pyo3::intern!(py, "Every"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Once(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Once);
                ::pyo3::pyobject_native_type_info!(
                    Once,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.when.Once")
                );
                ::pyo3::pyobject_native_type_extract!(Once);
                #[automatically_derived]
                impl Once {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.when"))?
                            .getattr(::pyo3::intern!(py, "Once"))?
                            .call0()?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "__call__"))?
                            .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Ratio(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Ratio);
                ::pyo3::pyobject_native_type_info!(
                    Ratio,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.when.Ratio")
                );
                ::pyo3::pyobject_native_type_extract!(Ratio);
                #[automatically_derived]
                impl Ratio {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        ratio: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ratio"), ratio)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.when"))?
                            .getattr(::pyo3::intern!(py, "Ratio"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Until(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Until);
                ::pyo3::pyobject_native_type_info!(
                    Until,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.when.Until")
                );
                ::pyo3::pyobject_native_type_extract!(Until);
                #[automatically_derived]
                impl Until {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        until: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "until"), until)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.when"))?
                            .getattr(::pyo3::intern!(py, "Until"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
            }
            ///
            pub mod worker {
                ///
                #[repr(transparent)]
                pub struct BlockingWorker(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(BlockingWorker);
                ::pyo3::pyobject_native_type_info!(
                    BlockingWorker,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.BlockingWorker")
                );
                ::pyo3::pyobject_native_type_extract!(BlockingWorker);
                #[automatically_derived]
                impl BlockingWorker {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "BlockingWorker"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///
                    pub fn wait<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "wait"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Future(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Future);
                ::pyo3::pyobject_native_type_info!(
                    Future,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.Future")
                );
                ::pyo3::pyobject_native_type_extract!(Future);
                #[automatically_derived]
                impl Future {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        receive: &'py ::pyo3::types::PyAny,
                        callid: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "receive"), receive)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "callid"), callid)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "Future"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "__call__"))?
                            .extract()
                    }
                }
                ///An enumeration.
                #[repr(transparent)]
                pub struct Message(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Message);
                ::pyo3::pyobject_native_type_info!(
                    Message,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.Message")
                );
                ::pyo3::pyobject_native_type_extract!(Message);
                #[automatically_derived]
                impl Message {
                    ///Initialize self.  See help(type(self)) for accurate signature.
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = args;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "Message"))?
                            .call1(__internal_args)?
                            .extract()
                    }
                    /**
                    Either returns an existing member, or creates a new enum class.

                    This method is used both when an enum class is given a value to match
                    to an enumeration member (i.e. Color(3)) and for the functional API
                    (i.e. Color = Enum('Color', names='RED GREEN BLUE')).

                    When used for the functional API:

                    `value` will be the name of the new class.

                    `names` should be either a string of white-space/comma delimited names
                    (values will start at `start`), or an iterator/mapping of name, value pairs.

                    `module` should be set to the module this class is being created in;
                    if it is not set, an attempt to find that module will be made, but if
                    it fails the class will not be picklable.

                    `qualname` should be set to the actual location this class can be found
                    at in its module; by default it is set to the global scope.  If this is
                    not correct, unpickling will fail in some circumstances.

                    `type`, if set, will be mixed in as the first base class.
                    */
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                        names: &'py ::pyo3::types::PyAny,
                        module: &'py ::pyo3::types::PyAny,
                        qualname: &'py ::pyo3::types::PyAny,
                        r#type: &'py ::pyo3::types::PyAny,
                        start: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "names"), names)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "module"), module)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "qualname"), qualname)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "type"), r#type)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
                        self.call_method(
                            ::pyo3::intern!(py, "__call__"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `ERROR` attribute
                    pub fn ERROR<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "ERROR"))?.extract()
                    }
                    ///Setter for the `ERROR` attribute
                    pub fn set_ERROR<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "ERROR"), value)?;
                        Ok(())
                    }
                    ///Getter for the `OK` attribute
                    pub fn OK<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "OK"))?.extract()
                    }
                    ///Setter for the `OK` attribute
                    pub fn set_OK<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "OK"), value)?;
                        Ok(())
                    }
                    ///Getter for the `RESULT` attribute
                    pub fn RESULT<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "RESULT"))?.extract()
                    }
                    ///Setter for the `RESULT` attribute
                    pub fn set_RESULT<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "RESULT"), value)?;
                        Ok(())
                    }
                    ///Getter for the `RUN` attribute
                    pub fn RUN<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "RUN"))?.extract()
                    }
                    ///Setter for the `RUN` attribute
                    pub fn set_RUN<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "RUN"), value)?;
                        Ok(())
                    }
                    ///Getter for the `STOP` attribute
                    pub fn STOP<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py self::Message> {
                        self.getattr(::pyo3::intern!(py, "STOP"))?.extract()
                    }
                    ///Setter for the `STOP` attribute
                    pub fn set_STOP<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py self::Message,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "STOP"), value)?;
                        Ok(())
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ProcessPipeWorker(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ProcessPipeWorker);
                ::pyo3::pyobject_native_type_info!(
                    ProcessPipeWorker,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.ProcessPipeWorker")
                );
                ::pyo3::pyobject_native_type_extract!(ProcessPipeWorker);
                #[automatically_derived]
                impl ProcessPipeWorker {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                        initializers: &'py ::pyo3::types::PyAny,
                        daemon: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "initializers"), initializers)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "daemon"), daemon)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "ProcessPipeWorker"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///
                    pub fn wait<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "wait"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ProcessWorker(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ProcessWorker);
                ::pyo3::pyobject_native_type_info!(
                    ProcessWorker,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.ProcessWorker")
                );
                ::pyo3::pyobject_native_type_extract!(ProcessWorker);
                #[automatically_derived]
                impl ProcessWorker {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                        initializers: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "initializers"), initializers)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "ProcessWorker"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///
                    pub fn wait<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "wait"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ThreadWorker(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ThreadWorker);
                ::pyo3::pyobject_native_type_info!(
                    ThreadWorker,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.ThreadWorker")
                );
                ::pyo3::pyobject_native_type_extract!(ThreadWorker);
                #[automatically_derived]
                impl ThreadWorker {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "ThreadWorker"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///
                    pub fn wait<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "wait"))?.extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Worker(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Worker);
                ::pyo3::pyobject_native_type_info!(
                    Worker,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.worker.Worker")
                );
                ::pyo3::pyobject_native_type_extract!(Worker);
                #[automatically_derived]
                impl Worker {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        r#fn: &'py ::pyo3::types::PyAny,
                        strategy: &'py ::pyo3::types::PyAny,
                        state: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "strategy"), strategy)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.worker"))?
                            .getattr(::pyo3::intern!(py, "Worker"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn close<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "close"))?.extract()
                    }
                    ///Getter for the `initializers` attribute
                    pub fn initializers<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<Vec<&'py ::pyo3::types::PyAny>> {
                        self.getattr(::pyo3::intern!(py, "initializers"))?.extract()
                    }
                    ///Setter for the `initializers` attribute
                    pub fn set_initializers<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &[&'py ::pyo3::types::PyAny],
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "initializers"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn wait<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "wait"))?.extract()
                    }
                }
            }
            ///
            pub mod wrappers {
                ///
                #[repr(transparent)]
                pub struct ActionRepeat(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ActionRepeat);
                ::pyo3::pyobject_native_type_info!(
                    ActionRepeat,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.ActionRepeat")
                );
                ::pyo3::pyobject_native_type_extract!(ActionRepeat);
                #[automatically_derived]
                impl ActionRepeat {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        repeat: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "repeat"), repeat)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "ActionRepeat"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct CheckSpaces(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(CheckSpaces);
                ::pyo3::pyobject_native_type_info!(
                    CheckSpaces,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.CheckSpaces")
                );
                ::pyo3::pyobject_native_type_extract!(CheckSpaces);
                #[automatically_derived]
                impl CheckSpaces {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "CheckSpaces"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ClipAction(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ClipAction);
                ::pyo3::pyobject_native_type_info!(
                    ClipAction,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.ClipAction")
                );
                ::pyo3::pyobject_native_type_extract!(ClipAction);
                #[automatically_derived]
                impl ClipAction {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        key: &'py ::pyo3::types::PyAny,
                        low: &'py ::pyo3::types::PyAny,
                        high: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "low"), low)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "high"), high)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "ClipAction"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct DiscretizeAction(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(DiscretizeAction);
                ::pyo3::pyobject_native_type_info!(
                    DiscretizeAction,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.core.wrappers.DiscretizeAction"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(DiscretizeAction);
                #[automatically_derived]
                impl DiscretizeAction {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        key: &'py ::pyo3::types::PyAny,
                        bins: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "bins"), bins)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "DiscretizeAction"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ExpandScalars(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ExpandScalars);
                ::pyo3::pyobject_native_type_info!(
                    ExpandScalars,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.ExpandScalars")
                );
                ::pyo3::pyobject_native_type_extract!(ExpandScalars);
                #[automatically_derived]
                impl ExpandScalars {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "ExpandScalars"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct FlattenTwoDimActions(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(FlattenTwoDimActions);
                ::pyo3::pyobject_native_type_info!(
                    FlattenTwoDimActions,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.core.wrappers.FlattenTwoDimActions"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(FlattenTwoDimActions);
                #[automatically_derived]
                impl FlattenTwoDimActions {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "FlattenTwoDimActions"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct FlattenTwoDimObs(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(FlattenTwoDimObs);
                ::pyo3::pyobject_native_type_info!(
                    FlattenTwoDimObs,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.core.wrappers.FlattenTwoDimObs"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(FlattenTwoDimObs);
                #[automatically_derived]
                impl FlattenTwoDimObs {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "FlattenTwoDimObs"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct NormalizeAction(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(NormalizeAction);
                ::pyo3::pyobject_native_type_info!(
                    NormalizeAction,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.NormalizeAction")
                );
                ::pyo3::pyobject_native_type_extract!(NormalizeAction);
                #[automatically_derived]
                impl NormalizeAction {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        key: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "NormalizeAction"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct OneHotAction(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(OneHotAction);
                ::pyo3::pyobject_native_type_info!(
                    OneHotAction,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.OneHotAction")
                );
                ::pyo3::pyobject_native_type_extract!(OneHotAction);
                #[automatically_derived]
                impl OneHotAction {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        key: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "OneHotAction"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `act_space` attribute
                    pub fn act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "act_space"))?.extract()
                    }
                    ///Setter for the `act_space` attribute
                    pub fn set_act_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "act_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct RenderImage(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(RenderImage);
                ::pyo3::pyobject_native_type_info!(
                    RenderImage,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.RenderImage")
                );
                ::pyo3::pyobject_native_type_extract!(RenderImage);
                #[automatically_derived]
                impl RenderImage {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        key: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "key"), key)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "RenderImage"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct ResizeImage(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(ResizeImage);
                ::pyo3::pyobject_native_type_info!(
                    ResizeImage,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.ResizeImage")
                );
                ::pyo3::pyobject_native_type_extract!(ResizeImage);
                #[automatically_derived]
                impl ResizeImage {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        size: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "size"), size)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "ResizeImage"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///Getter for the `obs_space` attribute
                    pub fn obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "obs_space"))?.extract()
                    }
                    ///Setter for the `obs_space` attribute
                    pub fn set_obs_space<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        value: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<()> {
                        self.setattr(::pyo3::intern!(py, "obs_space"), value)?;
                        Ok(())
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct RestartOnException(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(RestartOnException);
                ::pyo3::pyobject_native_type_info!(
                    RestartOnException,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.core.wrappers.RestartOnException"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(RestartOnException);
                #[automatically_derived]
                impl RestartOnException {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        ctor: &'py ::pyo3::types::PyAny,
                        exceptions: &'py ::pyo3::types::PyAny,
                        window: &'py ::pyo3::types::PyAny,
                        maxfails: &'py ::pyo3::types::PyAny,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                        __internal_kwargs
                            .set_item(::pyo3::intern!(py, "exceptions"), exceptions)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "window"), window)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "maxfails"), maxfails)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "RestartOnException"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct TimeLimit(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(TimeLimit);
                ::pyo3::pyobject_native_type_info!(
                    TimeLimit,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.core.wrappers.TimeLimit")
                );
                ::pyo3::pyobject_native_type_extract!(TimeLimit);
                #[automatically_derived]
                impl TimeLimit {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        env: &'py ::pyo3::types::PyAny,
                        duration: &'py ::pyo3::types::PyAny,
                        reset: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "duration"), duration)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "reset"), reset)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.core.wrappers"))?
                            .getattr(::pyo3::intern!(py, "TimeLimit"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn step<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        action: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                        self.call_method(
                            ::pyo3::intern!(py, "step"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                pub use super::space as spacelib;
            }
        }
        ///
        pub mod replay {
            pub use self::generic::Generic;
            pub use self::naive_chunks::NaiveChunks;
            pub use self::replays::Uniform;
            pub use self::reverb::Reverb;
            ///
            pub mod chunk {
                ///
                #[repr(transparent)]
                pub struct Chunk(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Chunk);
                ::pyo3::pyobject_native_type_info!(
                    Chunk,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.chunk.Chunk")
                );
                ::pyo3::pyobject_native_type_extract!(Chunk);
                #[automatically_derived]
                impl Chunk {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        size: &'py ::pyo3::types::PyAny,
                        successor: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "size"), size)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "successor"), successor)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.chunk"))?
                            .getattr(::pyo3::intern!(py, "Chunk"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn append<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        self.call_method(
                            ::pyo3::intern!(py, "append"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn load<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        filename: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "filename"), filename)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.chunk"))?
                            .getattr(::pyo3::intern!(py, "Chunk"))?
                            .call_method(
                                ::pyo3::intern!(py, "load"),
                                __internal_args,
                                Some(__internal_kwargs),
                            )?
                            .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        directory: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn scan<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        directory: &'py ::pyo3::types::PyAny,
                        capacity: &'py ::pyo3::types::PyAny,
                        shorten: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "shorten"), shorten)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.chunk"))?
                            .getattr(::pyo3::intern!(py, "Chunk"))?
                            .call_method(
                                ::pyo3::intern!(py, "scan"),
                                __internal_args,
                                Some(__internal_kwargs),
                            )?
                            .extract()
                    }
                }
            }
            ///
            pub mod generic {
                ///
                #[repr(transparent)]
                pub struct Generic(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Generic);
                ::pyo3::pyobject_native_type_info!(
                    Generic,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.generic.Generic")
                );
                ::pyo3::pyobject_native_type_extract!(Generic);
                #[automatically_derived]
                impl Generic {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        length: &'py ::pyo3::types::PyAny,
                        capacity: &'py ::pyo3::types::PyAny,
                        remover: &'py ::pyo3::types::PyAny,
                        sampler: &'py ::pyo3::types::PyAny,
                        limiter: &'py ::pyo3::types::PyAny,
                        directory: &'py ::pyo3::types::PyAny,
                        overlap: &'py ::pyo3::types::PyAny,
                        online: &'py ::pyo3::types::PyAny,
                        chunks: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "length"), length)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "remover"), remover)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "sampler"), sampler)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "limiter"), limiter)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "overlap"), overlap)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "online"), online)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "chunks"), chunks)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.generic"))?
                            .getattr(::pyo3::intern!(py, "Generic"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        worker: &'py ::pyo3::types::PyAny,
                        load: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "load"), load)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn dataset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "dataset"))?.extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        data: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn prioritize<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        ids: &'py ::pyo3::types::PyAny,
                        prios: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ids"), ids)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prios"), prios)?;
                        self.call_method(
                            ::pyo3::intern!(py, "prioritize"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `stats` attribute
                    pub fn stats<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stats"))?.extract()
                    }
                }
                pub use super::saver;
                ///
                pub fn wait<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    predicate: &'py ::pyo3::types::PyAny,
                    message: &'py ::pyo3::types::PyAny,
                    sleep: &'py ::pyo3::types::PyAny,
                    notify: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "predicate"), predicate)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "message"), message)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "sleep"), sleep)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "notify"), notify)?;
                    py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.generic"))?
                        .call_method(
                            ::pyo3::intern!(py, "wait"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
            }
            ///
            pub mod limiters {
                ///
                #[repr(transparent)]
                pub struct MinSize(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(MinSize);
                ::pyo3::pyobject_native_type_info!(
                    MinSize,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.limiters.MinSize")
                );
                ::pyo3::pyobject_native_type_extract!(MinSize);
                #[automatically_derived]
                impl MinSize {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        minimum: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "minimum"), minimum)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.limiters"))?
                            .getattr(::pyo3::intern!(py, "MinSize"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn want_insert<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_insert"))?
                            .extract()
                    }
                    ///
                    pub fn want_load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_load"))?
                            .extract()
                    }
                    ///
                    pub fn want_remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_remove"))?
                            .extract()
                    }
                    ///
                    pub fn want_sample<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_sample"))?
                            .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Queue(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Queue);
                ::pyo3::pyobject_native_type_info!(
                    Queue,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.limiters.Queue")
                );
                ::pyo3::pyobject_native_type_extract!(Queue);
                #[automatically_derived]
                impl Queue {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        capacity: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.limiters"))?
                            .getattr(::pyo3::intern!(py, "Queue"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn want_insert<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_insert"))?
                            .extract()
                    }
                    ///
                    pub fn want_load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_load"))?
                            .extract()
                    }
                    ///
                    pub fn want_remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_remove"))?
                            .extract()
                    }
                    ///
                    pub fn want_sample<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_sample"))?
                            .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct SamplesPerInsert(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(SamplesPerInsert);
                ::pyo3::pyobject_native_type_info!(
                    SamplesPerInsert,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.replay.limiters.SamplesPerInsert"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(SamplesPerInsert);
                #[automatically_derived]
                impl SamplesPerInsert {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        samples_per_insert: &'py ::pyo3::types::PyAny,
                        tolerance: &'py ::pyo3::types::PyAny,
                        minimum: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(
                            ::pyo3::intern!(py, "samples_per_insert"),
                            samples_per_insert,
                        )?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "tolerance"), tolerance)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "minimum"), minimum)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.limiters"))?
                            .getattr(::pyo3::intern!(py, "SamplesPerInsert"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn want_insert<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_insert"))?
                            .extract()
                    }
                    ///
                    pub fn want_load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_load"))?
                            .extract()
                    }
                    ///
                    pub fn want_remove<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_remove"))?
                            .extract()
                    }
                    ///
                    pub fn want_sample<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "want_sample"))?
                            .extract()
                    }
                }
            }
            ///
            pub mod naive_chunks {
                ///
                #[repr(transparent)]
                pub struct NaiveChunks(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(NaiveChunks);
                ::pyo3::pyobject_native_type_info!(
                    NaiveChunks,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some(
                        "dreamerv3.embodied.replay.naive_chunks.NaiveChunks"
                    )
                );
                ::pyo3::pyobject_native_type_extract!(NaiveChunks);
                #[automatically_derived]
                impl NaiveChunks {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        length: &'py ::pyo3::types::PyAny,
                        capacity: &'py ::pyo3::types::PyAny,
                        directory: &'py ::pyo3::types::PyAny,
                        chunks: &'py ::pyo3::types::PyAny,
                        seed: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "length"), length)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "chunks"), chunks)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                        py.import(::pyo3::intern!(
                            py,
                            "dreamerv3.embodied.replay.naive_chunks"
                        ))?
                        .getattr(::pyo3::intern!(py, "NaiveChunks"))?
                        .call(__internal_args, Some(__internal_kwargs))?
                        .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        worker: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn dataset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "dataset"))?.extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        data: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `stats` attribute
                    pub fn stats<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stats"))?.extract()
                    }
                }
                pub use super::chunk as chunklib;
            }
            ///
            pub mod replays {
                ///
                #[repr(transparent)]
                pub struct Uniform(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Uniform);
                ::pyo3::pyobject_native_type_info!(
                    Uniform,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.replays.Uniform")
                );
                ::pyo3::pyobject_native_type_extract!(Uniform);
                #[automatically_derived]
                impl Uniform {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        length: u64,
                        capacity: u64,
                        directory: &std::path::Path,
                        online: bool,
                        chunks: usize,
                        min_size: usize,
                        samples_per_insert: &'py ::pyo3::types::PyAny,
                        tolerance: usize,
                        seed: usize,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "length"), length)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "online"), online)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "chunks"), chunks)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "min_size"), min_size)?;
                        __internal_kwargs.set_item(
                            ::pyo3::intern!(py, "samples_per_insert"),
                            samples_per_insert,
                        )?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "tolerance"), tolerance)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.replays"))?
                            .getattr(::pyo3::intern!(py, "Uniform"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        worker: &'py ::pyo3::types::PyAny,
                        load: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "load"), load)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn dataset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "dataset"))?.extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        data: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn prioritize<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        ids: &'py ::pyo3::types::PyAny,
                        prios: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ids"), ids)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prios"), prios)?;
                        self.call_method(
                            ::pyo3::intern!(py, "prioritize"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `stats` attribute
                    pub fn stats<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stats"))?.extract()
                    }
                }
                pub use super::generic;
                pub use super::limiters;
                pub use super::selectors;
            }
            ///
            pub mod reverb {
                ///
                #[repr(transparent)]
                pub struct Reverb(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Reverb);
                ::pyo3::pyobject_native_type_info!(
                    Reverb,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.reverb.Reverb")
                );
                ::pyo3::pyobject_native_type_extract!(Reverb);
                #[automatically_derived]
                impl Reverb {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        length: &'py ::pyo3::types::PyAny,
                        capacity: &'py ::pyo3::types::PyAny,
                        directory: &'py ::pyo3::types::PyAny,
                        chunks: &'py ::pyo3::types::PyAny,
                        flush: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "length"), length)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "chunks"), chunks)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "flush"), flush)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.reverb"))?
                            .getattr(::pyo3::intern!(py, "Reverb"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        worker: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn dataset<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "dataset"))?.extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        data: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn prioritize<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        ids: &'py ::pyo3::types::PyAny,
                        prios: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "ids"), ids)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "prios"), prios)?;
                        self.call_method(
                            ::pyo3::intern!(py, "prioritize"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///Getter for the `stats` attribute
                    pub fn stats<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.getattr(::pyo3::intern!(py, "stats"))?.extract()
                    }
                }
            }
            ///
            pub mod saver {
                ///
                #[repr(transparent)]
                pub struct Saver(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Saver);
                ::pyo3::pyobject_native_type_info!(
                    Saver,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.saver.Saver")
                );
                ::pyo3::pyobject_native_type_extract!(Saver);
                #[automatically_derived]
                impl Saver {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        directory: &'py ::pyo3::types::PyAny,
                        chunks: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "chunks"), chunks)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.saver"))?
                            .getattr(::pyo3::intern!(py, "Saver"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///Call self as a function.
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                        kwargs: &'py ::pyo3::types::PyDict,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = args;
                        self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                            .extract()
                    }
                    ///
                    pub fn add<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        step: &'py ::pyo3::types::PyAny,
                        worker: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "worker"), worker)?;
                        self.call_method(
                            ::pyo3::intern!(py, "add"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn load<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        capacity: &'py ::pyo3::types::PyAny,
                        length: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "capacity"), capacity)?;
                        __internal_kwargs.set_item(::pyo3::intern!(py, "length"), length)?;
                        self.call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                    ///
                    pub fn save<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                        wait: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "wait"), wait)?;
                        self.call_method(
                            ::pyo3::intern!(py, "save"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                    }
                }
                pub use super::chunk as chunklib;
            }
            ///
            pub mod selectors {
                ///
                #[repr(transparent)]
                pub struct Fifo(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Fifo);
                ::pyo3::pyobject_native_type_info!(
                    Fifo,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.selectors.Fifo")
                );
                ::pyo3::pyobject_native_type_extract!(Fifo);
                #[automatically_derived]
                impl Fifo {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.selectors"))?
                            .getattr(::pyo3::intern!(py, "Fifo"))?
                            .call0()?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "__call__"))?
                            .extract()
                    }
                }
                ///
                #[repr(transparent)]
                pub struct Uniform(::pyo3::PyAny);
                ::pyo3::pyobject_native_type_named!(Uniform);
                ::pyo3::pyobject_native_type_info!(
                    Uniform,
                    ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                    ::std::option::Option::Some("dreamerv3.embodied.replay.selectors.Uniform")
                );
                ::pyo3::pyobject_native_type_extract!(Uniform);
                #[automatically_derived]
                impl Uniform {
                    ///
                    pub fn new<'py>(
                        py: ::pyo3::marker::Python<'py>,
                        seed: &'py ::pyo3::types::PyAny,
                    ) -> ::pyo3::PyResult<&'py Self> {
                        let __internal_args = ();
                        let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                        __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                        py.import(::pyo3::intern!(py, "dreamerv3.embodied.replay.selectors"))?
                            .getattr(::pyo3::intern!(py, "Uniform"))?
                            .call(__internal_args, Some(__internal_kwargs))?
                            .extract()
                    }
                    ///
                    pub fn call<'py>(
                        &'py self,
                        py: ::pyo3::marker::Python<'py>,
                    ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                        self.call_method0(::pyo3::intern!(py, "__call__"))?
                            .extract()
                    }
                }
            }
        }
        pub use self::core::distr::run;
    }
    ///
    pub mod expl {
        ///
        #[repr(transparent)]
        pub struct Disag(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Disag);
        ::pyo3::pyobject_native_type_info!(
            Disag,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.expl.Disag")
        );
        ::pyo3::pyobject_native_type_extract!(Disag);
        #[automatically_derived]
        impl Disag {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                wm: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "wm"), wm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.expl"))?
                    .getattr(::pyo3::intern!(py, "Disag"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                traj: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "traj"), traj)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        pub use super::jaxutils;
        pub use super::nets;
        pub use super::ninjax as nj;
        ///
        pub fn sg<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.expl"))?
                .call_method(
                    ::pyo3::intern!(py, "<lambda>"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    ///
    pub mod jaxagent {
        ///
        #[repr(transparent)]
        pub struct JAXAgent(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(JAXAgent);
        ::pyo3::pyobject_native_type_info!(
            JAXAgent,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxagent.JAXAgent")
        );
        ::pyo3::pyobject_native_type_extract!(JAXAgent);
        #[automatically_derived]
        impl JAXAgent {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                agent_cls: &'py ::pyo3::types::PyAny,
                obs_space: &'py ::pyo3::types::PyAny,
                act_space: &'py ::pyo3::types::PyAny,
                step: &'py ::pyo3::types::PyAny,
                config: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "agent_cls"), agent_cls)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "obs_space"), obs_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act_space"), act_space)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxagent"))?
                    .getattr(::pyo3::intern!(py, "JAXAgent"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///Getter for the `configs` attribute
            pub fn configs<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                self.getattr(::pyo3::intern!(py, "configs"))?.extract()
            }
            ///Setter for the `configs` attribute
            pub fn set_configs<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "configs"), value)?;
                Ok(())
            }
            ///
            pub fn dataset<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                generator: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "generator"), generator)?;
                self.call_method(
                    ::pyo3::intern!(py, "dataset"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn load<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "load"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn policy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                obs: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
                mode: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                self.call_method(
                    ::pyo3::intern!(py, "policy"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn report<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "report"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn save<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "save"))?.extract()
            }
            ///
            pub fn sync<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "sync"))?.extract()
            }
            ///
            pub fn train<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "train"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        pub fn Wrapper<'py>(
            py: ::pyo3::marker::Python<'py>,
            agent_cls: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "agent_cls"), agent_cls)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxagent"))?
                .call_method(
                    ::pyo3::intern!(py, "Wrapper"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        pub use super::jaxutils;
        pub use super::ninjax as nj;
    }
    ///
    pub mod jaxutils {
        ///
        #[repr(transparent)]
        pub struct DiscDist(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(DiscDist);
        ::pyo3::pyobject_native_type_info!(
            DiscDist,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.DiscDist")
        );
        ::pyo3::pyobject_native_type_extract!(DiscDist);
        #[automatically_derived]
        impl DiscDist {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                logits: &'py ::pyo3::types::PyAny,
                dims: &'py ::pyo3::types::PyAny,
                low: &'py ::pyo3::types::PyAny,
                high: &'py ::pyo3::types::PyAny,
                transfwd: &'py ::pyo3::types::PyAny,
                transbwd: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "logits"), logits)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dims"), dims)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "low"), low)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "high"), high)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "transfwd"), transfwd)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "transbwd"), transbwd)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "DiscDist"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///
            pub fn log_prob<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "log_prob"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn mean<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mean"))?.extract()
            }
            ///
            pub fn mode<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mode"))?.extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct MSEDist(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(MSEDist);
        ::pyo3::pyobject_native_type_info!(
            MSEDist,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.MSEDist")
        );
        ::pyo3::pyobject_native_type_extract!(MSEDist);
        #[automatically_derived]
        impl MSEDist {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                mode: &'py ::pyo3::types::PyAny,
                dims: &'py ::pyo3::types::PyAny,
                agg: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dims"), dims)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "agg"), agg)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "MSEDist"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///
            pub fn log_prob<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "log_prob"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn mean<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mean"))?.extract()
            }
            ///
            pub fn mode<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mode"))?.extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Moments(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Moments);
        ::pyo3::pyobject_native_type_info!(
            Moments,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.Moments")
        );
        ::pyo3::pyobject_native_type_extract!(Moments);
        #[automatically_derived]
        impl Moments {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                r#impl: &'py ::pyo3::types::PyAny,
                decay: &'py ::pyo3::types::PyAny,
                max: &'py ::pyo3::types::PyAny,
                eps: &'py ::pyo3::types::PyAny,
                perclo: &'py ::pyo3::types::PyAny,
                perchi: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "impl"), r#impl)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "decay"), decay)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "max"), max)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "eps"), eps)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "perclo"), perclo)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "perchi"), perchi)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "Moments"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn stats<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "stats"))?.extract()
            }
            ///
            pub fn update<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "update"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct OneHotDist(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(OneHotDist);
        ::pyo3::pyobject_native_type_info!(
            OneHotDist,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.OneHotDist")
        );
        ::pyo3::pyobject_native_type_extract!(OneHotDist);
        #[automatically_derived]
        impl OneHotDist {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                logits: &'py ::pyo3::types::PyAny,
                probs: &'py ::pyo3::types::PyAny,
                dtype: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "logits"), logits)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "probs"), probs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dtype"), dtype)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "OneHotDist"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            /**Python `bool` describing behavior when a stat is undefined.

            Stats return +/- infinity when it makes sense. E.g., the variance of a
            Cauchy distribution is infinity. However, sometimes the statistic is
            undefined, e.g., if a distribution's pdf does not achieve a maximum within
            the support of the distribution, the mode is undefined. If the mean is
            undefined, then by definition the variance is undefined. E.g. the mean for
            Student's T for df = 1 is undefined (no clear way to say it is either + or -
            infinity), so the variance = E[(X - mean)**2] is also undefined.

            Returns:
              allow_nan_stats: Python `bool`.
            */
            pub fn allow_nan_stats<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "allow_nan_stats"))?
                    .extract()
            }
            /**Shape of a single sample from a single event index as a `TensorShape`.

            May be partially defined or unknown.

            The batch dimensions are indexes into independent, non-identical
            parameterizations of this distribution.

            Returns:
              batch_shape: `TensorShape`, possibly unknown.
            */
            pub fn batch_shape<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "batch_shape"))?.extract()
            }
            ///The `DType` of `Tensor`s handled by this `Distribution`.
            pub fn dtype<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "dtype"))?.extract()
            }
            /**Shape of a single sample from a single batch as a `TensorShape`.

            May be partially defined or unknown.

            Returns:
              event_shape: `TensorShape`, possibly unknown.
            */
            pub fn event_shape<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "event_shape"))?.extract()
            }
            /**Instantiates a distribution that maximizes the likelihood of `x`.

            Args:
              value: a `Tensor` valid sample from this distribution family.
              sample_ndims: Positive `int` Tensor number of leftmost dimensions of
                `value` that index i.i.d. samples.
                Default value: `1`.
              validate_args: Python `bool`, default `False`. When `True`, distribution
                parameters are checked for validity despite possibly degrading runtime
                performance. When `False`, invalid inputs may silently render incorrect
                outputs.
                Default value: `False`.
              **init_kwargs: Additional keyword arguments passed through to
                `cls.__init__`. These take precedence in case of collision with the
                fitted parameters; for example,
                `tfd.Normal.experimental_fit([1., 1.], scale=20.)` returns a Normal
                distribution with `scale=20.` rather than the maximum likelihood
                parameter `scale=0.`.
            Returns:
              maximum_likelihood_instance: instance of `cls` with parameters that
                maximize the likelihood of `value`.
            */
            pub fn experimental_fit<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
                sample_ndims: &'py ::pyo3::types::PyAny,
                validate_args: &'py ::pyo3::types::PyAny,
                init_kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = init_kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "sample_ndims"), sample_ndims)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "validate_args"), validate_args)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "OneHotDist"))?
                    .call_method(
                        ::pyo3::intern!(py, "experimental_fit"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///The list or structure of lists of active shard axis names.
            pub fn experimental_shard_axis_names<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "experimental_shard_axis_names"))?
                    .extract()
            }
            ///Input argument `logits`.
            pub fn logits<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "logits"))?.extract()
            }
            ///Name prepended to all ops created by this `Distribution`.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            /**Shapes of parameters given the desired shape of a call to `sample()`.

            This is a class method that describes what key/value arguments are required
            to instantiate the given `Distribution` so that a particular shape is
            returned for that instance's call to `sample()`.

            Subclasses should override class method `_param_shapes`.

            Args:
              sample_shape: `Tensor` or python list/tuple. Desired shape of a call to
                `sample()`.
              name: name to prepend ops with.

            Returns:
              `dict` of parameter name to `Tensor` shapes.
            */
            pub fn param_shapes<'py>(
                py: ::pyo3::marker::Python<'py>,
                sample_shape: &'py ::pyo3::types::PyAny,
                name: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "sample_shape"), sample_shape)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "OneHotDist"))?
                    .call_method(
                        ::pyo3::intern!(py, "param_shapes"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            /**param_shapes with static (i.e. `TensorShape`) shapes.

            This is a class method that describes what key/value arguments are required
            to instantiate the given `Distribution` so that a particular shape is
            returned for that instance's call to `sample()`. Assumes that the sample's
            shape is known statically.

            Subclasses should override class method `_param_shapes` to return
            constant-valued tensors when constant values are fed.

            Args:
              sample_shape: `TensorShape` or python list/tuple. Desired shape of a call
                to `sample()`.

            Returns:
              `dict` of parameter name to `TensorShape`.

            Raises:
              ValueError: if `sample_shape` is a `TensorShape` and is not fully defined.
            */
            pub fn param_static_shapes<'py>(
                py: ::pyo3::marker::Python<'py>,
                sample_shape: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "sample_shape"), sample_shape)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "OneHotDist"))?
                    .call_method(
                        ::pyo3::intern!(py, "param_static_shapes"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            /**Returns a dict mapping constructor arg names to property annotations.

            This dict should include an entry for each of the distribution's
            `Tensor`-valued constructor arguments.

            Distribution subclasses are not required to implement
            `_parameter_properties`, so this method may raise `NotImplementedError`.
            Providing a `_parameter_properties` implementation enables several advanced
            features, including:
              - Distribution batch slicing (`sliced_distribution = distribution[i:j]`).
              - Automatic inference of `_batch_shape` and
                `_batch_shape_tensor`, which must otherwise be computed explicitly.
              - Automatic instantiation of the distribution within TFP's internal
                property tests.
              - Automatic construction of 'trainable' instances of the distribution
                using appropriate bijectors to avoid violating parameter constraints.
                This enables the distribution family to be used easily as a
                surrogate posterior in variational inference.

            In the future, parameter property annotations may enable additional
            functionality; for example, returning Distribution instances from
            `tf.vectorized_map`.

            Args:
              dtype: Optional float `dtype` to assume for continuous-valued parameters.
                Some constraining bijectors require advance knowledge of the dtype
                because certain constants (e.g., `tfb.Softplus.low`) must be
                instantiated with the same dtype as the values to be transformed.
              num_classes: Optional `int` `Tensor` number of classes to assume when
                inferring the shape of parameters for categorical-like distributions.
                Otherwise ignored.

            Returns:
              parameter_properties: A
                `str -> `tfp.python.internal.parameter_properties.ParameterProperties`
                dict mapping constructor argument names to `ParameterProperties`
                instances.
            Raises:
              NotImplementedError: if the distribution class does not implement
                `_parameter_properties`.
            */
            pub fn parameter_properties<'py>(
                py: ::pyo3::marker::Python<'py>,
                dtype: &'py ::pyo3::types::PyAny,
                num_classes: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "dtype"), dtype)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "num_classes"), num_classes)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "OneHotDist"))?
                    .call_method(
                        ::pyo3::intern!(py, "parameter_properties"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
            }
            ///Dictionary of parameters used to instantiate this `Distribution`.
            pub fn parameters<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "parameters"))?.extract()
            }
            ///Input argument `probs`.
            pub fn probs<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "probs"))?.extract()
            }
            /**Describes how samples from the distribution are reparameterized.

            Currently this is one of the static instances
            `tfd.FULLY_REPARAMETERIZED` or `tfd.NOT_REPARAMETERIZED`.

            Returns:
              An instance of `ReparameterizationType`.
            */
            pub fn reparameterization_type<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "reparameterization_type"))?
                    .extract()
            }
            ///
            pub fn sample<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                sample_shape: &'py ::pyo3::types::PyAny,
                seed: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "sample_shape"), sample_shape)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                self.call_method(
                    ::pyo3::intern!(py, "sample"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `trainable_variables` attribute
            pub fn trainable_variables<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "trainable_variables"))?
                    .extract()
            }
            ///Python `bool` indicating possibly expensive checks are enabled.
            pub fn validate_args<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "validate_args"))?
                    .extract()
            }
            ///Getter for the `variables` attribute
            pub fn variables<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "variables"))?.extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Optimizer(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Optimizer);
        ::pyo3::pyobject_native_type_info!(
            Optimizer,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.Optimizer")
        );
        ::pyo3::pyobject_native_type_extract!(Optimizer);
        #[automatically_derived]
        impl Optimizer {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                lr: &'py ::pyo3::types::PyAny,
                opt: &'py ::pyo3::types::PyAny,
                eps: &'py ::pyo3::types::PyAny,
                clip: &'py ::pyo3::types::PyAny,
                warmup: &'py ::pyo3::types::PyAny,
                wd: &'py ::pyo3::types::PyAny,
                wd_pattern: &'py ::pyo3::types::PyAny,
                lateclip: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "lr"), lr)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "opt"), opt)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "eps"), eps)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "clip"), clip)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "warmup"), warmup)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "wd"), wd)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "wd_pattern"), wd_pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "lateclip"), lateclip)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "Optimizer"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                modules: &'py ::pyo3::types::PyAny,
                lossfn: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                has_aux: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "modules"), modules)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "lossfn"), lossfn)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "has_aux"), has_aux)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `PARAM_COUNTS` attribute
            pub fn PARAM_COUNTS<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                self.getattr(::pyo3::intern!(py, "PARAM_COUNTS"))?.extract()
            }
            ///Setter for the `PARAM_COUNTS` attribute
            pub fn set_PARAM_COUNTS<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "PARAM_COUNTS"), value)?;
                Ok(())
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct SlowUpdater(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(SlowUpdater);
        ::pyo3::pyobject_native_type_info!(
            SlowUpdater,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.SlowUpdater")
        );
        ::pyo3::pyobject_native_type_extract!(SlowUpdater);
        #[automatically_derived]
        impl SlowUpdater {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                src: &'py ::pyo3::types::PyAny,
                dst: &'py ::pyo3::types::PyAny,
                fraction: &'py ::pyo3::types::PyAny,
                period: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "src"), src)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dst"), dst)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "fraction"), fraction)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "period"), period)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "SlowUpdater"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "__call__"))?
                    .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct SymlogDist(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(SymlogDist);
        ::pyo3::pyobject_native_type_info!(
            SymlogDist,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.jaxutils.SymlogDist")
        );
        ::pyo3::pyobject_native_type_extract!(SymlogDist);
        #[automatically_derived]
        impl SymlogDist {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                mode: &'py ::pyo3::types::PyAny,
                dims: &'py ::pyo3::types::PyAny,
                dist: &'py ::pyo3::types::PyAny,
                agg: &'py ::pyo3::types::PyAny,
                tol: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dims"), dims)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dist"), dist)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "agg"), agg)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "tol"), tol)?;
                py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                    .getattr(::pyo3::intern!(py, "SymlogDist"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///
            pub fn log_prob<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "log_prob"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn mean<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mean"))?.extract()
            }
            ///
            pub fn mode<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "mode"))?.extract()
            }
        }
        ///
        pub fn balance_stats<'py>(
            py: ::pyo3::marker::Python<'py>,
            dist: &'py ::pyo3::types::PyAny,
            target: &'py ::pyo3::types::PyAny,
            thres: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "dist"), dist)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "target"), target)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "thres"), thres)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "balance_stats"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn cast_to_compute<'py>(
            py: ::pyo3::marker::Python<'py>,
            values: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "values"), values)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "cast_to_compute"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn late_grad_clip<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "late_grad_clip"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        pub use super::ninjax as nj;
        ///
        pub fn parallel<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method0(::pyo3::intern!(py, "parallel"))?
                .extract()
        }
        ///
        pub fn scan<'py>(
            py: ::pyo3::marker::Python<'py>,
            r#fn: &'py ::pyo3::types::PyAny,
            inputs: &'py ::pyo3::types::PyAny,
            start: &'py ::pyo3::types::PyAny,
            unroll: &'py ::pyo3::types::PyAny,
            modify: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "fn"), r#fn)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "start"), start)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "unroll"), unroll)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "modify"), modify)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "scan"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn sg<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "<lambda>"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn subsample<'py>(
            py: ::pyo3::marker::Python<'py>,
            values: &'py ::pyo3::types::PyAny,
            amount: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "values"), values)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "amount"), amount)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "subsample"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn symexp<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "symexp"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn symlog<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "symlog"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn tensorstats<'py>(
            py: ::pyo3::marker::Python<'py>,
            tensor: &'py ::pyo3::types::PyAny,
            prefix: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "tensor"), tensor)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "prefix"), prefix)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "tensorstats"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn tree_keys<'py>(
            py: ::pyo3::marker::Python<'py>,
            params: &'py ::pyo3::types::PyAny,
            prefix: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "params"), params)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "prefix"), prefix)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "tree_keys"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn video_grid<'py>(
            py: ::pyo3::marker::Python<'py>,
            video: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "video"), video)?;
            py.import(::pyo3::intern!(py, "dreamerv3.jaxutils"))?
                .call_method(
                    ::pyo3::intern!(py, "video_grid"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    ///
    pub mod nets {
        ///
        #[repr(transparent)]
        pub struct Conv2D(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Conv2D);
        ::pyo3::pyobject_native_type_info!(
            Conv2D,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Conv2D")
        );
        ::pyo3::pyobject_native_type_extract!(Conv2D);
        #[automatically_derived]
        impl Conv2D {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                depth: &'py ::pyo3::types::PyAny,
                kernel: &'py ::pyo3::types::PyAny,
                stride: &'py ::pyo3::types::PyAny,
                transp: &'py ::pyo3::types::PyAny,
                act: &'py ::pyo3::types::PyAny,
                norm: &'py ::pyo3::types::PyAny,
                pad: &'py ::pyo3::types::PyAny,
                bias: &'py ::pyo3::types::PyAny,
                preact: &'py ::pyo3::types::PyAny,
                winit: &'py ::pyo3::types::PyAny,
                fan: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "depth"), depth)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "kernel"), kernel)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "stride"), stride)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "transp"), transp)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act"), act)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "norm"), norm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "pad"), pad)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "bias"), bias)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "preact"), preact)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "winit"), winit)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "fan"), fan)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Conv2D"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                hidden: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "hidden"), hidden)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Dist(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Dist);
        ::pyo3::pyobject_native_type_info!(
            Dist,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Dist")
        );
        ::pyo3::pyobject_native_type_extract!(Dist);
        #[automatically_derived]
        impl Dist {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                shape: &'py ::pyo3::types::PyAny,
                dist: &'py ::pyo3::types::PyAny,
                outscale: &'py ::pyo3::types::PyAny,
                outnorm: &'py ::pyo3::types::PyAny,
                minstd: &'py ::pyo3::types::PyAny,
                maxstd: &'py ::pyo3::types::PyAny,
                unimix: &'py ::pyo3::types::PyAny,
                bins: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dist"), dist)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "outscale"), outscale)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "outnorm"), outnorm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "minstd"), minstd)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "maxstd"), maxstd)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "unimix"), unimix)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "bins"), bins)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Dist"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                inputs: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn inner<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                inputs: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                self.call_method(
                    ::pyo3::intern!(py, "inner"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct ImageDecoderResnet(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(ImageDecoderResnet);
        ::pyo3::pyobject_native_type_info!(
            ImageDecoderResnet,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.ImageDecoderResnet")
        );
        ::pyo3::pyobject_native_type_extract!(ImageDecoderResnet);
        #[automatically_derived]
        impl ImageDecoderResnet {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                shape: &'py ::pyo3::types::PyAny,
                depth: &'py ::pyo3::types::PyAny,
                blocks: &'py ::pyo3::types::PyAny,
                resize: &'py ::pyo3::types::PyAny,
                minres: &'py ::pyo3::types::PyAny,
                sigmoid: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "depth"), depth)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "blocks"), blocks)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "resize"), resize)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "minres"), minres)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "sigmoid"), sigmoid)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "ImageDecoderResnet"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct ImageEncoderResnet(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(ImageEncoderResnet);
        ::pyo3::pyobject_native_type_info!(
            ImageEncoderResnet,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.ImageEncoderResnet")
        );
        ::pyo3::pyobject_native_type_extract!(ImageEncoderResnet);
        #[automatically_derived]
        impl ImageEncoderResnet {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                depth: &'py ::pyo3::types::PyAny,
                blocks: &'py ::pyo3::types::PyAny,
                resize: &'py ::pyo3::types::PyAny,
                minres: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "depth"), depth)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "blocks"), blocks)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "resize"), resize)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "minres"), minres)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "ImageEncoderResnet"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Initializer(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Initializer);
        ::pyo3::pyobject_native_type_info!(
            Initializer,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Initializer")
        );
        ::pyo3::pyobject_native_type_extract!(Initializer);
        #[automatically_derived]
        impl Initializer {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                dist: &'py ::pyo3::types::PyAny,
                scale: &'py ::pyo3::types::PyAny,
                fan: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "dist"), dist)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "scale"), scale)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "fan"), fan)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Initializer"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                shape: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Input(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Input);
        ::pyo3::pyobject_native_type_info!(
            Input,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Input")
        );
        ::pyo3::pyobject_native_type_extract!(Input);
        #[automatically_derived]
        impl Input {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                keys: &'py ::pyo3::types::PyAny,
                dims: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dims"), dims)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Input"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                inputs: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Linear(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Linear);
        ::pyo3::pyobject_native_type_info!(
            Linear,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Linear")
        );
        ::pyo3::pyobject_native_type_extract!(Linear);
        #[automatically_derived]
        impl Linear {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                units: &'py ::pyo3::types::PyAny,
                act: &'py ::pyo3::types::PyAny,
                norm: &'py ::pyo3::types::PyAny,
                bias: &'py ::pyo3::types::PyAny,
                outscale: &'py ::pyo3::types::PyAny,
                outnorm: &'py ::pyo3::types::PyAny,
                winit: &'py ::pyo3::types::PyAny,
                fan: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "units"), units)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "act"), act)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "norm"), norm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "bias"), bias)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "outscale"), outscale)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "outnorm"), outnorm)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "winit"), winit)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "fan"), fan)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Linear"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct MLP(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(MLP);
        ::pyo3::pyobject_native_type_info!(
            MLP,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.MLP")
        );
        ::pyo3::pyobject_native_type_extract!(MLP);
        #[automatically_derived]
        impl MLP {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                shape: &'py ::pyo3::types::PyAny,
                layers: &'py ::pyo3::types::PyAny,
                units: &'py ::pyo3::types::PyAny,
                inputs: &'py ::pyo3::types::PyAny,
                dims: &'py ::pyo3::types::PyAny,
                symlog_inputs: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "shape"), shape)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "layers"), layers)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "units"), units)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "dims"), dims)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "symlog_inputs"), symlog_inputs)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "MLP"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                inputs: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct MultiDecoder(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(MultiDecoder);
        ::pyo3::pyobject_native_type_info!(
            MultiDecoder,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.MultiDecoder")
        );
        ::pyo3::pyobject_native_type_extract!(MultiDecoder);
        #[automatically_derived]
        impl MultiDecoder {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                shapes: &'py ::pyo3::types::PyAny,
                inputs: &'py ::pyo3::types::PyAny,
                cnn_keys: &'py ::pyo3::types::PyAny,
                mlp_keys: &'py ::pyo3::types::PyAny,
                mlp_layers: &'py ::pyo3::types::PyAny,
                mlp_units: &'py ::pyo3::types::PyAny,
                cnn: &'py ::pyo3::types::PyAny,
                cnn_depth: &'py ::pyo3::types::PyAny,
                cnn_blocks: &'py ::pyo3::types::PyAny,
                image_dist: &'py ::pyo3::types::PyAny,
                vector_dist: &'py ::pyo3::types::PyAny,
                resize: &'py ::pyo3::types::PyAny,
                bins: &'py ::pyo3::types::PyAny,
                outscale: &'py ::pyo3::types::PyAny,
                minres: &'py ::pyo3::types::PyAny,
                cnn_sigmoid: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "shapes"), shapes)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_keys"), cnn_keys)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_keys"), mlp_keys)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_layers"), mlp_layers)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_units"), mlp_units)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn"), cnn)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_depth"), cnn_depth)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_blocks"), cnn_blocks)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "image_dist"), image_dist)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "vector_dist"), vector_dist)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "resize"), resize)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "bins"), bins)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "outscale"), outscale)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "minres"), minres)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_sigmoid"), cnn_sigmoid)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "MultiDecoder"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                inputs: &'py ::pyo3::types::PyAny,
                drop_loss_indices: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "inputs"), inputs)?;
                __internal_kwargs
                    .set_item(::pyo3::intern!(py, "drop_loss_indices"), drop_loss_indices)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct MultiEncoder(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(MultiEncoder);
        ::pyo3::pyobject_native_type_info!(
            MultiEncoder,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.MultiEncoder")
        );
        ::pyo3::pyobject_native_type_extract!(MultiEncoder);
        #[automatically_derived]
        impl MultiEncoder {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                shapes: &'py ::pyo3::types::PyAny,
                cnn_keys: &'py ::pyo3::types::PyAny,
                mlp_keys: &'py ::pyo3::types::PyAny,
                mlp_layers: &'py ::pyo3::types::PyAny,
                mlp_units: &'py ::pyo3::types::PyAny,
                cnn: &'py ::pyo3::types::PyAny,
                cnn_depth: &'py ::pyo3::types::PyAny,
                cnn_blocks: &'py ::pyo3::types::PyAny,
                resize: &'py ::pyo3::types::PyAny,
                symlog_inputs: &'py ::pyo3::types::PyAny,
                minres: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "shapes"), shapes)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_keys"), cnn_keys)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_keys"), mlp_keys)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_layers"), mlp_layers)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "mlp_units"), mlp_units)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn"), cnn)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_depth"), cnn_depth)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cnn_blocks"), cnn_blocks)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "resize"), resize)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "symlog_inputs"), symlog_inputs)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "minres"), minres)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "MultiEncoder"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                data: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "data"), data)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct Norm(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Norm);
        ::pyo3::pyobject_native_type_info!(
            Norm,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.Norm")
        );
        ::pyo3::pyobject_native_type_extract!(Norm);
        #[automatically_derived]
        impl Norm {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                r#impl: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "impl"), r#impl)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "Norm"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                x: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct RSSM(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(RSSM);
        ::pyo3::pyobject_native_type_info!(
            RSSM,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.nets.RSSM")
        );
        ::pyo3::pyobject_native_type_extract!(RSSM);
        #[automatically_derived]
        impl RSSM {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                deter: &'py ::pyo3::types::PyAny,
                stoch: &'py ::pyo3::types::PyAny,
                classes: &'py ::pyo3::types::PyAny,
                unroll: &'py ::pyo3::types::PyAny,
                initial: &'py ::pyo3::types::PyAny,
                unimix: &'py ::pyo3::types::PyAny,
                action_clip: &'py ::pyo3::types::PyAny,
                kw: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = kw;
                __internal_kwargs.set_item(::pyo3::intern!(py, "deter"), deter)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "stoch"), stoch)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "classes"), classes)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "unroll"), unroll)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "initial"), initial)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "unimix"), unimix)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "action_clip"), action_clip)?;
                py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                    .getattr(::pyo3::intern!(py, "RSSM"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn dyn_loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                post: &'py ::pyo3::types::PyAny,
                prior: &'py ::pyo3::types::PyAny,
                r#impl: &'py ::pyo3::types::PyAny,
                free: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "post"), post)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "prior"), prior)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "impl"), r#impl)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "free"), free)?;
                self.call_method(
                    ::pyo3::intern!(py, "dyn_loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn get_dist<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                state: &'py ::pyo3::types::PyAny,
                argmax: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "argmax"), argmax)?;
                self.call_method(
                    ::pyo3::intern!(py, "get_dist"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn get_stoch<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                deter: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "deter"), deter)?;
                self.call_method(
                    ::pyo3::intern!(py, "get_stoch"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn imagine<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                action: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "imagine"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn img_step<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                prev_state: &'py ::pyo3::types::PyAny,
                prev_action: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "prev_state"), prev_state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "prev_action"), prev_action)?;
                self.call_method(
                    ::pyo3::intern!(py, "img_step"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn initial<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                bs: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "bs"), bs)?;
                self.call_method(
                    ::pyo3::intern!(py, "initial"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///
            pub fn obs_step<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                prev_state: &'py ::pyo3::types::PyAny,
                prev_action: &'py ::pyo3::types::PyAny,
                embed: &'py ::pyo3::types::PyAny,
                is_first: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "prev_state"), prev_state)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "prev_action"), prev_action)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "embed"), embed)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "is_first"), is_first)?;
                self.call_method(
                    ::pyo3::intern!(py, "obs_step"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn observe<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                embed: &'py ::pyo3::types::PyAny,
                action: &'py ::pyo3::types::PyAny,
                is_first: &'py ::pyo3::types::PyAny,
                state: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "embed"), embed)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "is_first"), is_first)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "state"), state)?;
                self.call_method(
                    ::pyo3::intern!(py, "observe"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn rep_loss<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                post: &'py ::pyo3::types::PyAny,
                prior: &'py ::pyo3::types::PyAny,
                r#impl: &'py ::pyo3::types::PyAny,
                free: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "post"), post)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "prior"), prior)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "impl"), r#impl)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "free"), free)?;
                self.call_method(
                    ::pyo3::intern!(py, "rep_loss"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        pub use super::jaxutils::cast_to_compute as cast;
        ///
        pub fn get_act<'py>(
            py: ::pyo3::marker::Python<'py>,
            name: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
            py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                .call_method(
                    ::pyo3::intern!(py, "get_act"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        pub use super::jaxutils;
        pub use super::ninjax as nj;
        ///
        pub fn sg<'py>(
            py: ::pyo3::marker::Python<'py>,
            x: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "x"), x)?;
            py.import(::pyo3::intern!(py, "dreamerv3.nets"))?
                .call_method(
                    ::pyo3::intern!(py, "<lambda>"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    ///
    pub mod ninjax {
        ///Getter for the `CONTEXT` attribute
        pub fn CONTEXT<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .getattr(::pyo3::intern!(py, "CONTEXT"))?
                .extract()
        }
        ///Setter for the `CONTEXT` attribute
        pub fn set_CONTEXT<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .setattr(::pyo3::intern!(py, "CONTEXT"), value)?;
            Ok(())
        }
        ///
        #[repr(transparent)]
        pub struct Context(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Context);
        ::pyo3::pyobject_native_type_info!(
            Context,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.Context")
        );
        ::pyo3::pyobject_native_type_extract!(Context);
        #[automatically_derived]
        impl Context {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                entries: &'py ::pyo3::types::PyAny,
                rng: &'py ::pyo3::types::PyAny,
                create: &'py ::pyo3::types::PyAny,
                modify: &'py ::pyo3::types::PyAny,
                ignore: &'py ::pyo3::types::PyAny,
                reserve: &'py ::pyo3::types::PyAny,
                name: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "entries"), entries)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "rng"), rng)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "create"), create)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "modify"), modify)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "ignore"), ignore)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "reserve"), reserve)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "Context"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///Call self as a function.
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///Getter for the `clear` attribute
            pub fn clear<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "clear"))?.extract()
            }
            ///Setter for the `clear` attribute
            pub fn set_clear<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "clear"), value)?;
                Ok(())
            }
            ///Getter for the `copy` attribute
            pub fn copy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "copy"))?.extract()
            }
            ///Setter for the `copy` attribute
            pub fn set_copy<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "copy"), value)?;
                Ok(())
            }
            ///Getter for the `get` attribute
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "get"))?.extract()
            }
            ///Setter for the `get` attribute
            pub fn set_get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "get"), value)?;
                Ok(())
            }
            ///Getter for the `items` attribute
            pub fn items<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "items"))?.extract()
            }
            ///Setter for the `items` attribute
            pub fn set_items<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "items"), value)?;
                Ok(())
            }
            ///Getter for the `keys` attribute
            pub fn keys<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "keys"))?.extract()
            }
            ///Setter for the `keys` attribute
            pub fn set_keys<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "keys"), value)?;
                Ok(())
            }
            ///Getter for the `pop` attribute
            pub fn pop<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "pop"))?.extract()
            }
            ///Setter for the `pop` attribute
            pub fn set_pop<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "pop"), value)?;
                Ok(())
            }
            ///Getter for the `popitem` attribute
            pub fn popitem<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "popitem"))?.extract()
            }
            ///Setter for the `popitem` attribute
            pub fn set_popitem<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "popitem"), value)?;
                Ok(())
            }
            ///Getter for the `setdefault` attribute
            pub fn setdefault<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "setdefault"))?.extract()
            }
            ///Setter for the `setdefault` attribute
            pub fn set_setdefault<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "setdefault"), value)?;
                Ok(())
            }
            ///
            pub fn update<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                entries: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "entries"), entries)?;
                self.call_method(
                    ::pyo3::intern!(py, "update"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `values` attribute
            pub fn values<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "values"))?.extract()
            }
            ///Setter for the `values` attribute
            pub fn set_values<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "values"), value)?;
                Ok(())
            }
        }
        ///
        #[repr(transparent)]
        pub struct FlaxModule(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(FlaxModule);
        ::pyo3::pyobject_native_type_info!(
            FlaxModule,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.FlaxModule")
        );
        ::pyo3::pyobject_native_type_extract!(FlaxModule);
        #[automatically_derived]
        impl FlaxModule {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                ctor: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "FlaxModule"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        #[repr(transparent)]
        pub struct HaikuModule(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(HaikuModule);
        ::pyo3::pyobject_native_type_info!(
            HaikuModule,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.HaikuModule")
        );
        ::pyo3::pyobject_native_type_extract!(HaikuModule);
        #[automatically_derived]
        impl HaikuModule {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                ctor: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "HaikuModule"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                self.call_method1(::pyo3::intern!(py, "__call__"), __internal_args)?
                    .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        /**Base class for users to inherit their modules from. Provides automatic
        name scoping via the meta class and helper functions for accessing state.*/
        #[repr(transparent)]
        pub struct Module(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Module);
        ::pyo3::pyobject_native_type_info!(
            Module,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.Module")
        );
        ::pyo3::pyobject_native_type_extract!(Module);
        #[automatically_derived]
        impl Module {
            ///Initialize self.  See help(type(self)) for accurate signature.
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "Module"))?
                    .call1(__internal_args)?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        /**Meta class that creates a unique path for each module instance and wraps
        the methods and properties of the module to enter the name scope.*/
        #[repr(transparent)]
        pub struct ModuleMeta(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(ModuleMeta);
        ::pyo3::pyobject_native_type_info!(
            ModuleMeta,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.ModuleMeta")
        );
        ::pyo3::pyobject_native_type_extract!(ModuleMeta);
        #[automatically_derived]
        impl ModuleMeta {
            ///Initialize self.  See help(type(self)) for accurate signature.
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "ModuleMeta"))?
                    .call1(__internal_args)?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                cls: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "cls"), cls)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Getter for the `mro` attribute
            pub fn mro<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "mro"))?.extract()
            }
            ///Setter for the `mro` attribute
            pub fn set_mro<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<()> {
                self.setattr(::pyo3::intern!(py, "mro"), value)?;
                Ok(())
            }
        }
        ///
        #[repr(transparent)]
        pub struct OptaxModule(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(OptaxModule);
        ::pyo3::pyobject_native_type_info!(
            OptaxModule,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.OptaxModule")
        );
        ::pyo3::pyobject_native_type_extract!(OptaxModule);
        #[automatically_derived]
        impl OptaxModule {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                ctor: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "OptaxModule"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            ///
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                loss: &'py ::pyo3::types::PyAny,
                keys: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "loss"), loss)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///Getter for the `SCOPE` attribute
        pub fn SCOPE<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<::std::string::String> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .getattr(::pyo3::intern!(py, "SCOPE"))?
                .extract()
        }
        ///Setter for the `SCOPE` attribute
        pub fn set_SCOPE<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &str,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .setattr(::pyo3::intern!(py, "SCOPE"), value)?;
            Ok(())
        }
        ///
        #[repr(transparent)]
        pub struct Variable(::pyo3::PyAny);
        ::pyo3::pyobject_native_type_named!(Variable);
        ::pyo3::pyobject_native_type_info!(
            Variable,
            ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
            ::std::option::Option::Some("dreamerv3.ninjax.Variable")
        );
        ::pyo3::pyobject_native_type_extract!(Variable);
        #[automatically_derived]
        impl Variable {
            ///
            pub fn new<'py>(
                py: ::pyo3::marker::Python<'py>,
                ctor: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py Self> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "ctor"), ctor)?;
                py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                    .getattr(::pyo3::intern!(py, "Variable"))?
                    .call(__internal_args, Some(__internal_kwargs))?
                    .extract()
            }
            /**This runs once per use module instance creation. It derives a unique
            name and path for the module instance.*/
            pub fn call<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                name: &'py ::pyo3::types::PyAny,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "__call__"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Retrieve or create a state entry that belongs to this module.
            pub fn get<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                args: impl ::pyo3::IntoPy<::pyo3::Py<::pyo3::types::PyTuple>>,
                kwargs: &'py ::pyo3::types::PyDict,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = args;
                let __internal_kwargs = kwargs;
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                self.call_method(
                    ::pyo3::intern!(py, "get"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Read the state entries of this module, optionally filtered by regex.
            pub fn getm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                pattern: &'py ::pyo3::types::PyAny,
                allow_empty: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "pattern"), pattern)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "allow_empty"), allow_empty)?;
                self.call_method(
                    ::pyo3::intern!(py, "getm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///The name of this module instance as a string.
            pub fn name<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "name"))?.extract()
            }
            ///The unique name scope of this module instance as a string.
            pub fn path<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.getattr(::pyo3::intern!(py, "path"))?.extract()
            }
            ///Update or create a single state entry that belongs to this module.
            pub fn put<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                name: &'py ::pyo3::types::PyAny,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "put"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///Update or create multiple state entries that belong to this module.
            pub fn putm<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                mapping: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "mapping"), mapping)?;
                self.call_method(
                    ::pyo3::intern!(py, "putm"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
            ///
            pub fn read<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                self.call_method0(::pyo3::intern!(py, "read"))?.extract()
            }
            ///
            pub fn write<'py>(
                &'py self,
                py: ::pyo3::marker::Python<'py>,
                value: &'py ::pyo3::types::PyAny,
            ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                let __internal_args = ();
                let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                __internal_kwargs.set_item(::pyo3::intern!(py, "value"), value)?;
                self.call_method(
                    ::pyo3::intern!(py, "write"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
            }
        }
        ///
        pub fn cond<'py>(
            py: ::pyo3::marker::Python<'py>,
            pred: &'py ::pyo3::types::PyAny,
            true_fun: &'py ::pyo3::types::PyAny,
            false_fun: &'py ::pyo3::types::PyAny,
            operands: &'py ::pyo3::types::PyTuple,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = operands;
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "pred"), pred)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "true_fun"), true_fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "false_fun"), false_fun)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "cond"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        /**Access and modify the global context from within an impure function. For
        advanced users only. Prefer to use module methods to access and modify state
        and rng() to get the next RNG key.*/
        pub fn context<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method0(::pyo3::intern!(py, "context"))?
                .extract()
        }
        /**Indicates whether the program is currently allowed to create state
        entries. Can use used for initialization logic that should be excluded from
        compiled functions.*/
        pub fn creating<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method0(::pyo3::intern!(py, "creating"))?
                .extract()
        }
        /**Compute the gradient of an impure function with respect to the specified
        state entries or modules. The transformed function returns a tuple containing
        the computed value, selected state entries, their gradients, and if
        applicable auxiliary outputs of the function.*/
        pub fn grad<'py>(
            py: ::pyo3::marker::Python<'py>,
            fun: &'py ::pyo3::types::PyAny,
            keys: &'py ::pyo3::types::PyAny,
            has_aux: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "fun"), fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "keys"), keys)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "has_aux"), has_aux)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "grad"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        /**Compiles a pure function for fast execution. Only the first call of the
        function is allowed to create state entries.*/
        pub fn jit<'py>(
            py: ::pyo3::marker::Python<'py>,
            fun: &'py ::pyo3::types::PyAny,
            r#static: &'py ::pyo3::types::PyAny,
            kwargs: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = kwargs;
            __internal_kwargs.set_item(::pyo3::intern!(py, "fun"), fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "static"), r#static)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "jit"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        /**Compiles n pure function for fast execution across multiple devices. Only
        the first call of the function is allowed to create state entries.*/
        pub fn pmap<'py>(
            py: ::pyo3::marker::Python<'py>,
            fun: &'py ::pyo3::types::PyAny,
            axis_name: &'py ::pyo3::types::PyAny,
            r#static: &'py ::pyo3::types::PyAny,
            kwargs: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = kwargs;
            __internal_kwargs.set_item(::pyo3::intern!(py, "fun"), fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "axis_name"), axis_name)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "static"), r#static)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "pmap"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        /**Wrap an impure function that uses global state to explicitly pass the
        state in and out. The result is a pure function that is composable with JAX
        transformation. The pure function can be used as follows:
        `out, state = fun(state, rng, *args, **kwargs)`.*/
        pub fn pure<'py>(
            py: ::pyo3::marker::Python<'py>,
            fun: &'py ::pyo3::types::PyAny,
            nested: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "fun"), fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "nested"), nested)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "pure"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///Split the global RNG key and return a new local key.
        pub fn rng<'py>(
            py: ::pyo3::marker::Python<'py>,
            amount: &'py ::pyo3::types::PyAny,
            reserve: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "amount"), amount)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "reserve"), reserve)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "rng"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn scan<'py>(
            py: ::pyo3::marker::Python<'py>,
            fun: &'py ::pyo3::types::PyAny,
            carry: &'py ::pyo3::types::PyAny,
            xs: &'py ::pyo3::types::PyAny,
            reverse: &'py ::pyo3::types::PyAny,
            unroll: &'py ::pyo3::types::PyAny,
            modify: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "fun"), fun)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "carry"), carry)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "xs"), xs)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "reverse"), reverse)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "unroll"), unroll)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "modify"), modify)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "scan"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        /**Enter a relative or absolute name scope. Name scopes are used to make
        names of state entries unique.*/
        pub fn scope<'py>(
            py: ::pyo3::marker::Python<'py>,
            name: &'py ::pyo3::types::PyAny,
            absolute: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "name"), name)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "absolute"), absolute)?;
            py.import(::pyo3::intern!(py, "dreamerv3.ninjax"))?
                .call_method(
                    ::pyo3::intern!(py, "scope"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    ///
    pub mod train {
        ///Getter for the `directory` attribute
        pub fn directory<'py>(
            py: ::pyo3::marker::Python<'py>,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .getattr(::pyo3::intern!(py, "directory"))?
                .extract()
        }
        ///Setter for the `directory` attribute
        pub fn set_directory<'py>(
            py: ::pyo3::marker::Python<'py>,
            value: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<()> {
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .setattr(::pyo3::intern!(py, "directory"), value)?;
            Ok(())
        }
        ///
        pub fn main<'py>(
            py: ::pyo3::marker::Python<'py>,
            argv: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "argv"), argv)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "main"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn make_env<'py>(
            py: ::pyo3::marker::Python<'py>,
            config: &'py ::pyo3::types::PyAny,
            overrides: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = overrides;
            __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "make_env"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn make_envs<'py>(
            py: ::pyo3::marker::Python<'py>,
            config: &'py ::pyo3::types::PyAny,
            overrides: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = overrides;
            __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "make_envs"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn make_logger<'py>(
            py: ::pyo3::marker::Python<'py>,
            parsed: &'py ::pyo3::types::PyAny,
            logdir: &'py ::pyo3::types::PyAny,
            step: &'py ::pyo3::types::PyAny,
            config: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "parsed"), parsed)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "logdir"), logdir)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "step"), step)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "make_logger"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn make_replay<'py>(
            py: ::pyo3::marker::Python<'py>,
            config: &'py ::pyo3::types::PyAny,
            directory: &'py ::pyo3::types::PyAny,
            is_eval: &'py ::pyo3::types::PyAny,
            rate_limit: &'py ::pyo3::types::PyAny,
            kwargs: &'py ::pyo3::types::PyDict,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = kwargs;
            __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "directory"), directory)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "is_eval"), is_eval)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "rate_limit"), rate_limit)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "make_replay"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
        ///
        pub fn wrap_env<'py>(
            py: ::pyo3::marker::Python<'py>,
            env: &'py ::pyo3::types::PyAny,
            config: &'py ::pyo3::types::PyAny,
        ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
            let __internal_args = ();
            let __internal_kwargs = ::pyo3::types::PyDict::new(py);
            __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
            __internal_kwargs.set_item(::pyo3::intern!(py, "config"), config)?;
            py.import(::pyo3::intern!(py, "dreamerv3.train"))?
                .call_method(
                    ::pyo3::intern!(py, "wrap_env"),
                    __internal_args,
                    Some(__internal_kwargs),
                )?
                .extract()
        }
    }
    pub use self::train::wrap_env;
}
