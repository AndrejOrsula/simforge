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
mod sb3_contrib {
    ///
    pub mod tqc {
        pub use self::policies::CnnPolicy;
        pub use self::policies::MultiInputPolicy;
        pub use self::policies::TQCPolicy as MlpPolicy;
        pub use self::tqc::TQC;
        ///
        pub mod policies {
            /**
            Actor network (policy) for TQC.

            :param observation_space: Obervation space
            :param action_space: Action space
            :param net_arch: Network architecture
            :param features_extractor: Network to extract features
                (a CNN when using images, a nn.Flatten() layer otherwise)
            :param features_dim: Number of features
            :param activation_fn: Activation function
            :param use_sde: Whether to use State Dependent Exploration or not
            :param log_std_init: Initial value for the log standard deviation
            :param full_std: Whether to use (n_features x n_actions) parameters
                for the std instead of only (n_features,) when using gSDE.
            :param use_expln: Use ``expln()`` function instead of ``exp()`` when using gSDE to ensure
                a positive standard deviation (cf paper). It allows to keep variance
                above zero and prevent it from growing too fast. In practice, ``exp()`` is usually enough.
            :param clip_mean: Clip the mean output when using gSDE to avoid numerical instability.
            :param normalize_images: Whether to normalize images or not,
                 dividing by 255.0 (True by default)
            */
            #[repr(transparent)]
            pub struct Actor(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Actor);
            ::pyo3::pyobject_native_type_info!(
                Actor,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.policies.Actor")
            );
            ::pyo3::pyobject_native_type_extract!(Actor);
            #[automatically_derived]
            impl Actor {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    net_arch: &[i64],
                    features_extractor: &'py ::pyo3::types::PyAny,
                    features_dim: i64,
                    activation_fn: &'py ::pyo3::types::PyType,
                    use_sde: bool,
                    log_std_init: f64,
                    full_std: bool,
                    use_expln: bool,
                    clip_mean: f64,
                    normalize_images: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "features_dim"), features_dim)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_std_init"), log_std_init)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "full_std"), full_std)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_expln"), use_expln)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "clip_mean"), clip_mean)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "normalize_images"), normalize_images)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "Actor"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///
                pub fn action_log_prob<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<(&'py ::pyo3::types::PyAny, &'py ::pyo3::types::PyAny)>
                {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    self.call_method(
                        ::pyo3::intern!(py, "action_log_prob"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    deterministic: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "deterministic"), deterministic)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Get the parameters for the action distribution.

                :param obs:
                :return:
                    Mean, standard deviation and optional keyword arguments.
                */
                pub fn get_action_dist_params<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<(
                    &'py ::pyo3::types::PyAny,
                    &'py ::pyo3::types::PyAny,
                    ::std::collections::HashMap<::std::string::String, &'py ::pyo3::types::PyAny>,
                )> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    self.call_method(
                        ::pyo3::intern!(py, "get_action_dist_params"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Retrieve the standard deviation of the action distribution.
                Only useful when using gSDE.
                It corresponds to ``th.exp(log_std)`` in the normal case,
                but is slightly different when using ``expln`` function
                (cf StateDependentNoiseDistribution doc).

                :return:
                */
                pub fn get_std<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "get_std"))?.extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "Actor"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                /**
                Sample new weights for the exploration matrix, when using gSDE.

                :param batch_size:
                */
                pub fn reset_noise<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    batch_size: i64,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    self.call_method(
                        ::pyo3::intern!(py, "reset_noise"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
            /**
            Policy class (with both actor and critic) for TQC.

            :param observation_space: Observation space
            :param action_space: Action space
            :param lr_schedule: Learning rate schedule (could be constant)
            :param net_arch: The specification of the policy and value networks.
            :param activation_fn: Activation function
            :param use_sde: Whether to use State Dependent Exploration or not
            :param log_std_init: Initial value for the log standard deviation
            :param use_expln: Use ``expln()`` function instead of ``exp()`` when using gSDE to ensure
                a positive standard deviation (cf paper). It allows to keep variance
                above zero and prevent it from growing too fast. In practice, ``exp()`` is usually enough.
            :param clip_mean: Clip the mean output when using gSDE to avoid numerical instability.
            :param features_extractor_class: Features extractor to use.
            :param normalize_images: Whether to normalize images or not,
                 dividing by 255.0 (True by default)
            :param optimizer_class: The optimizer to use,
                ``th.optim.Adam`` by default
            :param optimizer_kwargs: Additional keyword arguments,
                excluding the learning rate, to pass to the optimizer
            :param n_quantiles: Number of quantiles for the critic.
            :param n_critics: Number of critic networks to create.
            :param share_features_extractor: Whether to share or not the features extractor
                between the actor and the critic (this saves computation time)
            */
            #[repr(transparent)]
            pub struct CnnPolicy(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(CnnPolicy);
            ::pyo3::pyobject_native_type_info!(
                CnnPolicy,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.policies.CnnPolicy")
            );
            ::pyo3::pyobject_native_type_extract!(CnnPolicy);
            #[automatically_derived]
            impl CnnPolicy {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    lr_schedule: &'py ::pyo3::types::PyAny,
                    net_arch: &'py ::pyo3::types::PyAny,
                    activation_fn: &'py ::pyo3::types::PyType,
                    use_sde: bool,
                    log_std_init: f64,
                    use_expln: bool,
                    clip_mean: f64,
                    features_extractor_class: &'py ::pyo3::types::PyType,
                    features_extractor_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    normalize_images: bool,
                    optimizer_class: &'py ::pyo3::types::PyType,
                    optimizer_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    n_quantiles: i64,
                    n_critics: i64,
                    share_features_extractor: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "lr_schedule"), lr_schedule)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_std_init"), log_std_init)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_expln"), use_expln)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "clip_mean"), clip_mean)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_class"),
                        features_extractor_class,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_kwargs"),
                        features_extractor_kwargs,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "normalize_images"), normalize_images)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_class"), optimizer_class)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_kwargs"), optimizer_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_quantiles"), n_quantiles)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_critics"), n_critics)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "share_features_extractor"),
                        share_features_extractor,
                    )?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "CnnPolicy"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    deterministic: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "deterministic"), deterministic)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "CnnPolicy"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///
                pub fn make_actor<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Actor> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_actor"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn make_critic<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Critic> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_critic"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Sample new weights for the exploration matrix, when using gSDE.

                :param batch_size:
                */
                pub fn reset_noise<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    batch_size: i64,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    self.call_method(
                        ::pyo3::intern!(py, "reset_noise"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Put the policy in either training or evaluation mode.
                This affects certain modules, such as batch normalisation and dropout.
                :param mode: if true, set to training mode, else set to evaluation mode
                */
                pub fn set_training_mode<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    mode: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                    self.call_method(
                        ::pyo3::intern!(py, "set_training_mode"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
            /**
            Critic network (q-value function) for TQC.

            :param observation_space: Obervation space
            :param action_space: Action space
            :param net_arch: Network architecture
            :param features_extractor: Network to extract features
                (a CNN when using images, a nn.Flatten() layer otherwise)
            :param features_dim: Number of features
            :param activation_fn: Activation function
            :param normalize_images: Whether to normalize images or not,
                 dividing by 255.0 (True by default)
            :param share_features_extractor: Whether the features extractor is shared or not
                between the actor and the critic (this saves computation time)
            */
            #[repr(transparent)]
            pub struct Critic(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(Critic);
            ::pyo3::pyobject_native_type_info!(
                Critic,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.policies.Critic")
            );
            ::pyo3::pyobject_native_type_extract!(Critic);
            #[automatically_derived]
            impl Critic {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    net_arch: &[i64],
                    features_extractor: &'py ::pyo3::types::PyAny,
                    features_dim: i64,
                    activation_fn: &'py ::pyo3::types::PyType,
                    normalize_images: bool,
                    n_quantiles: i64,
                    n_critics: i64,
                    share_features_extractor: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "features_dim"), features_dim)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "normalize_images"), normalize_images)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_quantiles"), n_quantiles)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_critics"), n_critics)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "share_features_extractor"),
                        share_features_extractor,
                    )?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "Critic"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    action: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "action"), action)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "Critic"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
            }
            ///Getter for the `LOG_STD_MAX` attribute
            pub fn LOG_STD_MAX<'py>(py: ::pyo3::marker::Python<'py>) -> ::pyo3::PyResult<i64> {
                py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                    .getattr(::pyo3::intern!(py, "LOG_STD_MAX"))?
                    .extract()
            }
            ///Setter for the `LOG_STD_MAX` attribute
            pub fn set_LOG_STD_MAX<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: i64,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                    .setattr(::pyo3::intern!(py, "LOG_STD_MAX"), value)?;
                Ok(())
            }
            ///Getter for the `LOG_STD_MIN` attribute
            pub fn LOG_STD_MIN<'py>(py: ::pyo3::marker::Python<'py>) -> ::pyo3::PyResult<i64> {
                py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                    .getattr(::pyo3::intern!(py, "LOG_STD_MIN"))?
                    .extract()
            }
            ///Setter for the `LOG_STD_MIN` attribute
            pub fn set_LOG_STD_MIN<'py>(
                py: ::pyo3::marker::Python<'py>,
                value: i64,
            ) -> ::pyo3::PyResult<()> {
                py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                    .setattr(::pyo3::intern!(py, "LOG_STD_MIN"), value)?;
                Ok(())
            }
            /**
            Policy class (with both actor and critic) for TQC.

            :param observation_space: Observation space
            :param action_space: Action space
            :param lr_schedule: Learning rate schedule (could be constant)
            :param net_arch: The specification of the policy and value networks.
            :param activation_fn: Activation function
            :param use_sde: Whether to use State Dependent Exploration or not
            :param log_std_init: Initial value for the log standard deviation
            :param use_expln: Use ``expln()`` function instead of ``exp()`` when using gSDE to ensure
                a positive standard deviation (cf paper). It allows to keep variance
                above zero and prevent it from growing too fast. In practice, ``exp()`` is usually enough.
            :param clip_mean: Clip the mean output when using gSDE to avoid numerical instability.
            :param features_extractor_class: Features extractor to use.
            :param features_extractor_kwargs: Keyword arguments
                to pass to the feature extractor.
            :param normalize_images: Whether to normalize images or not,
                 dividing by 255.0 (True by default)
            :param optimizer_class: The optimizer to use,
                ``th.optim.Adam`` by default
            :param optimizer_kwargs: Additional keyword arguments,
                excluding the learning rate, to pass to the optimizer
            :param n_quantiles: Number of quantiles for the critic.
            :param n_critics: Number of critic networks to create.
            :param share_features_extractor: Whether to share or not the features extractor
                between the actor and the critic (this saves computation time)
            */
            #[repr(transparent)]
            pub struct TQCPolicy(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(TQCPolicy);
            ::pyo3::pyobject_native_type_info!(
                TQCPolicy,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.policies.TQCPolicy")
            );
            ::pyo3::pyobject_native_type_extract!(TQCPolicy);
            #[automatically_derived]
            impl TQCPolicy {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    lr_schedule: &'py ::pyo3::types::PyAny,
                    net_arch: &'py ::pyo3::types::PyAny,
                    activation_fn: &'py ::pyo3::types::PyType,
                    use_sde: bool,
                    log_std_init: f64,
                    use_expln: bool,
                    clip_mean: f64,
                    features_extractor_class: &'py ::pyo3::types::PyType,
                    features_extractor_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    normalize_images: bool,
                    optimizer_class: &'py ::pyo3::types::PyType,
                    optimizer_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    n_quantiles: i64,
                    n_critics: i64,
                    share_features_extractor: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "lr_schedule"), lr_schedule)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_std_init"), log_std_init)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_expln"), use_expln)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "clip_mean"), clip_mean)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_class"),
                        features_extractor_class,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_kwargs"),
                        features_extractor_kwargs,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "normalize_images"), normalize_images)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_class"), optimizer_class)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_kwargs"), optimizer_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_quantiles"), n_quantiles)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_critics"), n_critics)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "share_features_extractor"),
                        share_features_extractor,
                    )?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "TQCPolicy"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    deterministic: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "deterministic"), deterministic)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "TQCPolicy"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///
                pub fn make_actor<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Actor> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_actor"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn make_critic<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Critic> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_critic"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Sample new weights for the exploration matrix, when using gSDE.

                :param batch_size:
                */
                pub fn reset_noise<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    batch_size: i64,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    self.call_method(
                        ::pyo3::intern!(py, "reset_noise"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Put the policy in either training or evaluation mode.
                This affects certain modules, such as batch normalisation and dropout.
                :param mode: if true, set to training mode, else set to evaluation mode
                */
                pub fn set_training_mode<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    mode: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                    self.call_method(
                        ::pyo3::intern!(py, "set_training_mode"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
            /**
            Policy class (with both actor and critic) for TQC.

            :param observation_space: Observation space
            :param action_space: Action space
            :param lr_schedule: Learning rate schedule (could be constant)
            :param net_arch: The specification of the policy and value networks.
            :param activation_fn: Activation function
            :param use_sde: Whether to use State Dependent Exploration or not
            :param log_std_init: Initial value for the log standard deviation
            :param use_expln: Use ``expln()`` function instead of ``exp()`` when using gSDE to ensure
                a positive standard deviation (cf paper). It allows to keep variance
                above zero and prevent it from growing too fast. In practice, ``exp()`` is usually enough.
            :param clip_mean: Clip the mean output when using gSDE to avoid numerical instability.
            :param features_extractor_class: Features extractor to use.
            :param normalize_images: Whether to normalize images or not,
                 dividing by 255.0 (True by default)
            :param optimizer_class: The optimizer to use,
                ``th.optim.Adam`` by default
            :param optimizer_kwargs: Additional keyword arguments,
                excluding the learning rate, to pass to the optimizer
            :param n_quantiles: Number of quantiles for the critic.
            :param n_critics: Number of critic networks to create.
            :param share_features_extractor: Whether to share or not the features extractor
                between the actor and the critic (this saves computation time)
            */
            #[repr(transparent)]
            pub struct MultiInputPolicy(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(MultiInputPolicy);
            ::pyo3::pyobject_native_type_info!(
                MultiInputPolicy,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.policies.MultiInputPolicy")
            );
            ::pyo3::pyobject_native_type_extract!(MultiInputPolicy);
            #[automatically_derived]
            impl MultiInputPolicy {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    lr_schedule: &'py ::pyo3::types::PyAny,
                    net_arch: &'py ::pyo3::types::PyAny,
                    activation_fn: &'py ::pyo3::types::PyType,
                    use_sde: bool,
                    log_std_init: f64,
                    use_expln: bool,
                    clip_mean: f64,
                    features_extractor_class: &'py ::pyo3::types::PyType,
                    features_extractor_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    normalize_images: bool,
                    optimizer_class: &'py ::pyo3::types::PyType,
                    optimizer_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    n_quantiles: i64,
                    n_critics: i64,
                    share_features_extractor: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "lr_schedule"), lr_schedule)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_std_init"), log_std_init)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_expln"), use_expln)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "clip_mean"), clip_mean)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_class"),
                        features_extractor_class,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor_kwargs"),
                        features_extractor_kwargs,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "normalize_images"), normalize_images)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_class"), optimizer_class)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "optimizer_kwargs"), optimizer_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_quantiles"), n_quantiles)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_critics"), n_critics)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "share_features_extractor"),
                        share_features_extractor,
                    )?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "MultiInputPolicy"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                    deterministic: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "deterministic"), deterministic)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.policies"))?
                        .getattr(::pyo3::intern!(py, "MultiInputPolicy"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///
                pub fn make_actor<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Actor> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_actor"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn make_critic<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    features_extractor: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py self::Critic> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "features_extractor"),
                        features_extractor,
                    )?;
                    self.call_method(
                        ::pyo3::intern!(py, "make_critic"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Sample new weights for the exploration matrix, when using gSDE.

                :param batch_size:
                */
                pub fn reset_noise<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    batch_size: i64,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    self.call_method(
                        ::pyo3::intern!(py, "reset_noise"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Put the policy in either training or evaluation mode.
                This affects certain modules, such as batch normalisation and dropout.
                :param mode: if true, set to training mode, else set to evaluation mode
                */
                pub fn set_training_mode<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    mode: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "mode"), mode)?;
                    self.call_method(
                        ::pyo3::intern!(py, "set_training_mode"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
        }
        ///
        pub mod tqc {
            pub use super::policies::Actor;
            pub use super::policies::CnnPolicy;
            pub use super::policies::Critic;
            pub use super::policies::MultiInputPolicy;
            pub use super::policies::TQCPolicy as MlpPolicy;
            /**

            Controlling Overestimation Bias with Truncated Mixture of Continuous Distributional Quantile Critics.
            Paper: https://arxiv.org/abs/2005.04269
            This implementation uses SB3 SAC implementation as base.

            :param policy: The policy model to use (MlpPolicy, CnnPolicy, ...)
            :param env: The environment to learn from (if registered in Gym, can be str)
            :param learning_rate: learning rate for adam optimizer,
                the same learning rate will be used for all networks (Q-Values, Actor and Value function)
                it can be a function of the current progress remaining (from 1 to 0)
            :param buffer_size: size of the replay buffer
            :param learning_starts: how many steps of the model to collect transitions for before learning starts
            :param batch_size: Minibatch size for each gradient update
            :param tau: the soft update coefficient ("Polyak update", between 0 and 1)
            :param gamma: the discount factor
            :param train_freq: Update the model every ``train_freq`` steps. Alternatively pass a tuple of frequency and unit
                like ``(5, "step")`` or ``(2, "episode")``.
            :param gradient_steps: How many gradient update after each step
            :param action_noise: the action noise type (None by default), this can help
                for hard exploration problem. Cf common.noise for the different action noise type.
            :param replay_buffer_class: Replay buffer class to use (for instance ``HerReplayBuffer``).
                If ``None``, it will be automatically selected.
            :param replay_buffer_kwargs: Keyword arguments to pass to the replay buffer on creation.
            :param optimize_memory_usage: Enable a memory efficient variant of the replay buffer
                at a cost of more complexity.
                See https://github.com/DLR-RM/stable-baselines3/issues/37#issuecomment-637501195
            :param ent_coef: Entropy regularization coefficient. (Equivalent to
                inverse of reward scale in the original SAC paper.)  Controlling exploration/exploitation trade-off.
                Set it to 'auto' to learn it automatically (and 'auto_0.1' for using 0.1 as initial value)
            :param target_update_interval: update the target network every ``target_network_update_freq``
                gradient steps.
            :param target_entropy: target entropy when learning ``ent_coef`` (``ent_coef = 'auto'``)
            :param top_quantiles_to_drop_per_net: Number of quantiles to drop per network
            :param use_sde: Whether to use generalized State Dependent Exploration (gSDE)
                instead of action noise exploration (default: False)
            :param sde_sample_freq: Sample a new noise matrix every n steps when using gSDE
                Default: -1 (only sample at the beginning of the rollout)
            :param use_sde_at_warmup: Whether to use gSDE instead of uniform sampling
                during the warm up phase (before learning starts)
            :param stats_window_size: Window size for the rollout logging, specifying the number of episodes to average
                the reported success rate, mean episode length, and mean reward over
            :param tensorboard_log: the log location for tensorboard (if None, no logging)
            :param policy_kwargs: additional arguments to be passed to the policy on creation
            :param verbose: the verbosity level: 0 no output, 1 info, 2 debug
            :param seed: Seed for the pseudo random generators
            :param device: Device (cpu, cuda, ...) on which the code should be run.
                Setting it to auto, the code will be run on the GPU if possible.
            :param _init_setup_model: Whether or not to build the network at the creation of the instance
            */
            #[repr(transparent)]
            pub struct TQC(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(TQC);
            ::pyo3::pyobject_native_type_info!(
                TQC,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.tqc.tqc.TQC")
            );
            ::pyo3::pyobject_native_type_extract!(TQC);
            #[automatically_derived]
            impl TQC {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    policy: &'py ::pyo3::types::PyAny,
                    env: &'py ::pyo3::types::PyAny,
                    learning_rate: &'py ::pyo3::types::PyAny,
                    buffer_size: i64,
                    learning_starts: i64,
                    batch_size: i64,
                    tau: f64,
                    gamma: f64,
                    train_freq: &'py ::pyo3::types::PyAny,
                    gradient_steps: i64,
                    action_noise: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                    replay_buffer_class: ::std::option::Option<&'py ::pyo3::types::PyType>,
                    replay_buffer_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    optimize_memory_usage: bool,
                    ent_coef: &'py ::pyo3::types::PyAny,
                    target_update_interval: i64,
                    target_entropy: &'py ::pyo3::types::PyAny,
                    top_quantiles_to_drop_per_net: i64,
                    use_sde: bool,
                    sde_sample_freq: i64,
                    use_sde_at_warmup: bool,
                    stats_window_size: i64,
                    tensorboard_log: ::std::option::Option<::std::string::String>,
                    policy_kwargs: ::std::option::Option<&'py ::pyo3::types::PyDict>,
                    verbose: i64,
                    seed: ::std::option::Option<i64>,
                    device: &'py ::pyo3::types::PyAny,
                    _init_setup_model: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "learning_rate"), learning_rate)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "buffer_size"), buffer_size)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "learning_starts"), learning_starts)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "tau"), tau)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "gamma"), gamma)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "train_freq"), train_freq)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "gradient_steps"), gradient_steps)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_noise"), action_noise)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "replay_buffer_class"),
                        replay_buffer_class,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "replay_buffer_kwargs"),
                        replay_buffer_kwargs,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "optimize_memory_usage"),
                        optimize_memory_usage,
                    )?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "ent_coef"), ent_coef)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "target_update_interval"),
                        target_update_interval,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "target_entropy"), target_entropy)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "top_quantiles_to_drop_per_net"),
                        top_quantiles_to_drop_per_net,
                    )?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "sde_sample_freq"), sde_sample_freq)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "use_sde_at_warmup"), use_sde_at_warmup)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "stats_window_size"), stats_window_size)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "tensorboard_log"), tensorboard_log)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "policy_kwargs"), policy_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "verbose"), verbose)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "_init_setup_model"), _init_setup_model)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.tqc"))?
                        .getattr(::pyo3::intern!(py, "TQC"))?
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
                pub fn learn<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    total_timesteps: i64,
                    callback: &'py ::pyo3::types::PyAny,
                    log_interval: i64,
                    tb_log_name: &str,
                    reset_num_timesteps: bool,
                    progress_bar: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "total_timesteps"), total_timesteps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_interval"), log_interval)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "tb_log_name"), tb_log_name)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "reset_num_timesteps"),
                        reset_num_timesteps,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "progress_bar"), progress_bar)?;
                    self.call_method(
                        ::pyo3::intern!(py, "learn"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load the model from a zip-file.
                Warning: ``load`` re-creates the model from scratch, it does not update it in-place!
                For an in-place load use ``set_parameters`` instead.

                :param path: path to the file (or a file-like) where to
                    load the agent from
                :param env: the new environment to run the loaded model on
                    (can be None if you only need prediction from a trained model) has priority over any saved environment
                :param device: Device on which the code should run.
                :param custom_objects: Dictionary of objects to replace
                    upon loading. If a variable is present in this dictionary as a
                    key, it will not be deserialized and the corresponding item
                    will be used instead. Similar to custom_objects in
                    ``keras.models.load_model``. Useful when you have an object in
                    file that can not be deserialized.
                :param print_system_info: Whether to print system info from the saved model
                    and the current system info (useful to debug loading issues)
                :param force_reset: Force call to ``reset()`` before training
                    to avoid unexpected behavior.
                    See https://github.com/DLR-RM/stable-baselines3/issues/597
                :param kwargs: extra arguments to change the model when loading
                :return: new model instance with loaded parameters
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &std::path::Path,
                    env: &'py ::pyo3::types::PyAny,
                    device: &'py ::pyo3::types::PyAny,
                    custom_objects: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    print_system_info: bool,
                    force_reset: bool,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = kwargs;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "custom_objects"), custom_objects)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "print_system_info"), print_system_info)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "force_reset"), force_reset)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.tqc.tqc"))?
                        .getattr(::pyo3::intern!(py, "TQC"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///Getter for the logger object.
                pub fn logger<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "logger"))?.extract()
                }
                ///Getter for the `policy_aliases` attribute
                pub fn policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                    self.getattr(::pyo3::intern!(py, "policy_aliases"))?
                        .extract()
                }
                ///Setter for the `policy_aliases` attribute
                pub fn set_policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "policy_aliases"), value)?;
                    Ok(())
                }
                ///
                pub fn train<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    gradient_steps: i64,
                    batch_size: i64,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "gradient_steps"), gradient_steps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    self.call_method(
                        ::pyo3::intern!(py, "train"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            pub use super::policies::TQCPolicy;
        }
    }

    ///
    pub mod trpo {
        pub use self::trpo::TRPO;
        ///
        pub mod policies {}
        ///
        pub mod trpo {
            /**
            Trust Region Policy Optimization (TRPO)

            Paper: https://arxiv.org/abs/1502.05477
            Code: This implementation borrows code from OpenAI Spinning Up (https://github.com/openai/spinningup/)
            and Stable Baselines (TRPO from https://github.com/hill-a/stable-baselines)

            Introduction to TRPO: https://spinningup.openai.com/en/latest/algorithms/trpo.html

            :param policy: The policy model to use (MlpPolicy, CnnPolicy, ...)
            :param env: The environment to learn from (if registered in Gym, can be str)
            :param learning_rate: The learning rate for the value function, it can be a function
                of the current progress remaining (from 1 to 0)
            :param n_steps: The number of steps to run for each environment per update
                (i.e. rollout buffer size is n_steps * n_envs where n_envs is number of environment copies running in parallel)
                NOTE: n_steps * n_envs must be greater than 1 (because of the advantage normalization)
                See https://github.com/pytorch/pytorch/issues/29372
            :param batch_size: Minibatch size for the value function
            :param gamma: Discount factor
            :param cg_max_steps: maximum number of steps in the Conjugate Gradient algorithm
                for computing the Hessian vector product
            :param cg_damping: damping in the Hessian vector product computation
            :param line_search_shrinking_factor: step-size reduction factor for the line-search
                (i.e., ``theta_new = theta + alpha^i * step``)
            :param line_search_max_iter: maximum number of iteration
                for the backtracking line-search
            :param n_critic_updates: number of critic updates per policy update
            :param gae_lambda: Factor for trade-off of bias vs variance for Generalized Advantage Estimator
            :param use_sde: Whether to use generalized State Dependent Exploration (gSDE)
                instead of action noise exploration (default: False)
            :param sde_sample_freq: Sample a new noise matrix every n steps when using gSDE
                Default: -1 (only sample at the beginning of the rollout)
            :param rollout_buffer_class: Rollout buffer class to use. If ``None``, it will be automatically selected.
            :param rollout_buffer_kwargs: Keyword arguments to pass to the rollout buffer on creation
            :param normalize_advantage: Whether to normalize or not the advantage
            :param target_kl: Target Kullback-Leibler divergence between updates.
                Should be small for stability. Values like 0.01, 0.05.
            :param sub_sampling_factor: Sub-sample the batch to make computation faster
                see p40-42 of John Schulman thesis http://joschu.net/docs/thesis.pdf
            :param stats_window_size: Window size for the rollout logging, specifying the number of episodes to average
                the reported success rate, mean episode length, and mean reward over
            :param tensorboard_log: the log location for tensorboard (if None, no logging)
            :param policy_kwargs: additional arguments to be passed to the policy on creation
            :param verbose: the verbosity level: 0 no output, 1 info, 2 debug
            :param seed: Seed for the pseudo random generators
            :param device: Device (cpu, cuda, ...) on which the code should be run.
                Setting it to auto, the code will be run on the GPU if possible.
            :param _init_setup_model: Whether or not to build the network at the creation of the instance
            */
            #[repr(transparent)]
            pub struct TRPO(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(TRPO);
            ::pyo3::pyobject_native_type_info!(
                TRPO,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.trpo.trpo.TRPO")
            );
            ::pyo3::pyobject_native_type_extract!(TRPO);
            #[automatically_derived]
            impl TRPO {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    policy: &'py ::pyo3::types::PyAny,
                    env: &'py ::pyo3::types::PyAny,
                    learning_rate: &'py ::pyo3::types::PyAny,
                    n_steps: i64,
                    batch_size: i64,
                    gamma: f64,
                    cg_max_steps: i64,
                    cg_damping: f64,
                    line_search_shrinking_factor: f64,
                    line_search_max_iter: i64,
                    n_critic_updates: i64,
                    gae_lambda: f64,
                    use_sde: bool,
                    sde_sample_freq: i64,
                    rollout_buffer_class: ::std::option::Option<&'py ::pyo3::types::PyType>,
                    rollout_buffer_kwargs: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    normalize_advantage: bool,
                    target_kl: f64,
                    sub_sampling_factor: i64,
                    stats_window_size: i64,
                    tensorboard_log: ::std::option::Option<::std::string::String>,
                    policy_kwargs: ::std::option::Option<&'py ::pyo3::types::PyDict>,
                    verbose: i64,
                    seed: ::std::option::Option<i64>,
                    device: &'py ::pyo3::types::PyAny,
                    _init_setup_model: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "learning_rate"), learning_rate)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_steps"), n_steps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "gamma"), gamma)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "cg_max_steps"), cg_max_steps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "cg_damping"), cg_damping)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "line_search_shrinking_factor"),
                        line_search_shrinking_factor,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "line_search_max_iter"),
                        line_search_max_iter,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "n_critic_updates"), n_critic_updates)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "gae_lambda"), gae_lambda)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "sde_sample_freq"), sde_sample_freq)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "rollout_buffer_class"),
                        rollout_buffer_class,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "rollout_buffer_kwargs"),
                        rollout_buffer_kwargs,
                    )?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "normalize_advantage"),
                        normalize_advantage,
                    )?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "target_kl"), target_kl)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "sub_sampling_factor"),
                        sub_sampling_factor,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "stats_window_size"), stats_window_size)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "tensorboard_log"), tensorboard_log)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "policy_kwargs"), policy_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "verbose"), verbose)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "_init_setup_model"), _init_setup_model)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.trpo.trpo"))?
                        .getattr(::pyo3::intern!(py, "TRPO"))?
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
                /**
                Computes the matrix-vector product with the Fisher information matrix.

                :param params: list of parameters used to compute the Hessian
                :param grad_kl: flattened gradient of the KL divergence between the old and new policy
                :param vector: vector to compute the dot product the hessian-vector dot product with
                :param retain_graph: if True, the graph will be kept after computing the Hessian
                :return: Hessian-vector dot product (with damping)
                */
                pub fn hessian_vector_product<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    params: &[&'py ::pyo3::types::PyAny],
                    grad_kl: &'py ::pyo3::types::PyAny,
                    vector: &'py ::pyo3::types::PyAny,
                    retain_graph: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "params"), params)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "grad_kl"), grad_kl)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "vector"), vector)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "retain_graph"), retain_graph)?;
                    self.call_method(
                        ::pyo3::intern!(py, "hessian_vector_product"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn learn<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    total_timesteps: i64,
                    callback: &'py ::pyo3::types::PyAny,
                    log_interval: i64,
                    tb_log_name: &str,
                    reset_num_timesteps: bool,
                    progress_bar: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "total_timesteps"), total_timesteps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_interval"), log_interval)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "tb_log_name"), tb_log_name)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "reset_num_timesteps"),
                        reset_num_timesteps,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "progress_bar"), progress_bar)?;
                    self.call_method(
                        ::pyo3::intern!(py, "learn"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load the model from a zip-file.
                Warning: ``load`` re-creates the model from scratch, it does not update it in-place!
                For an in-place load use ``set_parameters`` instead.

                :param path: path to the file (or a file-like) where to
                    load the agent from
                :param env: the new environment to run the loaded model on
                    (can be None if you only need prediction from a trained model) has priority over any saved environment
                :param device: Device on which the code should run.
                :param custom_objects: Dictionary of objects to replace
                    upon loading. If a variable is present in this dictionary as a
                    key, it will not be deserialized and the corresponding item
                    will be used instead. Similar to custom_objects in
                    ``keras.models.load_model``. Useful when you have an object in
                    file that can not be deserialized.
                :param print_system_info: Whether to print system info from the saved model
                    and the current system info (useful to debug loading issues)
                :param force_reset: Force call to ``reset()`` before training
                    to avoid unexpected behavior.
                    See https://github.com/DLR-RM/stable-baselines3/issues/597
                :param kwargs: extra arguments to change the model when loading
                :return: new model instance with loaded parameters
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &std::path::Path,
                    env: &'py ::pyo3::types::PyAny,
                    device: &'py ::pyo3::types::PyAny,
                    custom_objects: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    print_system_info: bool,
                    force_reset: bool,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = kwargs;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "custom_objects"), custom_objects)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "print_system_info"), print_system_info)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "force_reset"), force_reset)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.trpo.trpo"))?
                        .getattr(::pyo3::intern!(py, "TRPO"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///Getter for the logger object.
                pub fn logger<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "logger"))?.extract()
                }
                ///Getter for the `policy_aliases` attribute
                pub fn policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                    self.getattr(::pyo3::intern!(py, "policy_aliases"))?
                        .extract()
                }
                ///Setter for the `policy_aliases` attribute
                pub fn set_policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "policy_aliases"), value)?;
                    Ok(())
                }
                /**
                Update policy using the currently gathered rollout buffer.
                */
                pub fn train<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "train"))?.extract()
                }
            }
        }
    }

    ///
    pub mod ppo_recurrent {
        pub use self::ppo_recurrent::RecurrentPPO;
        ///
        pub mod policies {}
        ///
        pub mod ppo_recurrent {
            /**
            Proximal Policy Optimization algorithm (PPO) (clip version)
            with support for recurrent policies (LSTM).

            Based on the original Stable Baselines 3 implementation.

            Introduction to PPO: https://spinningup.openai.com/en/latest/algorithms/ppo.html

            :param policy: The policy model to use (MlpPolicy, CnnPolicy, ...)
            :param env: The environment to learn from (if registered in Gym, can be str)
            :param learning_rate: The learning rate, it can be a function
                of the current progress remaining (from 1 to 0)
            :param n_steps: The number of steps to run for each environment per update
                (i.e. batch size is n_steps * n_env where n_env is number of environment copies running in parallel)
            :param batch_size: Minibatch size
            :param n_epochs: Number of epoch when optimizing the surrogate loss
            :param gamma: Discount factor
            :param gae_lambda: Factor for trade-off of bias vs variance for Generalized Advantage Estimator
            :param clip_range: Clipping parameter, it can be a function of the current progress
                remaining (from 1 to 0).
            :param clip_range_vf: Clipping parameter for the value function,
                it can be a function of the current progress remaining (from 1 to 0).
                This is a parameter specific to the OpenAI implementation. If None is passed (default),
                no clipping will be done on the value function.
                IMPORTANT: this clipping depends on the reward scaling.
            :param normalize_advantage: Whether to normalize or not the advantage
            :param ent_coef: Entropy coefficient for the loss calculation
            :param vf_coef: Value function coefficient for the loss calculation
            :param max_grad_norm: The maximum value for the gradient clipping
            :param target_kl: Limit the KL divergence between updates,
                because the clipping is not enough to prevent large update
                see issue #213 (cf https://github.com/hill-a/stable-baselines/issues/213)
                By default, there is no limit on the kl div.
            :param stats_window_size: Window size for the rollout logging, specifying the number of episodes to average
                the reported success rate, mean episode length, and mean reward over
            :param tensorboard_log: the log location for tensorboard (if None, no logging)
            :param policy_kwargs: additional arguments to be passed to the policy on creation
            :param verbose: the verbosity level: 0 no output, 1 info, 2 debug
            :param seed: Seed for the pseudo random generators
            :param device: Device (cpu, cuda, ...) on which the code should be run.
                Setting it to auto, the code will be run on the GPU if possible.
            :param _init_setup_model: Whether or not to build the network at the creation of the instance
            */
            #[repr(transparent)]
            pub struct RecurrentPPO(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(RecurrentPPO);
            ::pyo3::pyobject_native_type_info!(
                RecurrentPPO,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.ppo_recurrent.ppo_recurrent.RecurrentPPO")
            );
            ::pyo3::pyobject_native_type_extract!(RecurrentPPO);
            #[automatically_derived]
            impl RecurrentPPO {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    policy: &'py ::pyo3::types::PyAny,
                    env: &'py ::pyo3::types::PyAny,
                    learning_rate: &'py ::pyo3::types::PyAny,
                    n_steps: i64,
                    batch_size: ::std::option::Option<i64>,
                    n_epochs: i64,
                    gamma: f64,
                    gae_lambda: f64,
                    clip_range: &'py ::pyo3::types::PyAny,
                    clip_range_vf: &'py ::pyo3::types::PyAny,
                    normalize_advantage: bool,
                    ent_coef: f64,
                    vf_coef: f64,
                    max_grad_norm: f64,
                    use_sde: bool,
                    sde_sample_freq: i64,
                    target_kl: ::std::option::Option<f64>,
                    stats_window_size: i64,
                    tensorboard_log: ::std::option::Option<::std::string::String>,
                    policy_kwargs: ::std::option::Option<&'py ::pyo3::types::PyDict>,
                    verbose: i64,
                    seed: ::std::option::Option<i64>,
                    device: &'py ::pyo3::types::PyAny,
                    _init_setup_model: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "learning_rate"), learning_rate)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_steps"), n_steps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "batch_size"), batch_size)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_epochs"), n_epochs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "gamma"), gamma)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "gae_lambda"), gae_lambda)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "clip_range"), clip_range)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "clip_range_vf"), clip_range_vf)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "normalize_advantage"),
                        normalize_advantage,
                    )?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "ent_coef"), ent_coef)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "vf_coef"), vf_coef)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "max_grad_norm"), max_grad_norm)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "use_sde"), use_sde)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "sde_sample_freq"), sde_sample_freq)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "target_kl"), target_kl)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "stats_window_size"), stats_window_size)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "tensorboard_log"), tensorboard_log)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "policy_kwargs"), policy_kwargs)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "verbose"), verbose)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "_init_setup_model"), _init_setup_model)?;
                    py.import(::pyo3::intern!(
                        py,
                        "sb3_contrib.ppo_recurrent.ppo_recurrent"
                    ))?
                    .getattr(::pyo3::intern!(py, "RecurrentPPO"))?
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
                /**
                Collect experiences using the current policy and fill a ``RolloutBuffer``.
                The term rollout here refers to the model-free notion and should not
                be used with the concept of rollout used in model-based RL or planning.

                :param env: The training environment
                :param callback: Callback that will be called at each step
                    (and at the beginning and end of the rollout)
                :param rollout_buffer: Buffer to fill with rollouts
                :param n_steps: Number of experiences to collect per environment
                :return: True if function returned with at least `n_rollout_steps`
                    collected, False if callback terminated rollout prematurely.
                */
                pub fn collect_rollouts<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    env: &'py ::pyo3::types::PyAny,
                    callback: &'py ::pyo3::types::PyAny,
                    rollout_buffer: &'py ::pyo3::types::PyAny,
                    n_rollout_steps: i64,
                ) -> ::pyo3::PyResult<bool> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "rollout_buffer"), rollout_buffer)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "n_rollout_steps"), n_rollout_steps)?;
                    self.call_method(
                        ::pyo3::intern!(py, "collect_rollouts"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///
                pub fn learn<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    total_timesteps: i64,
                    callback: &'py ::pyo3::types::PyAny,
                    log_interval: i64,
                    tb_log_name: &str,
                    reset_num_timesteps: bool,
                    progress_bar: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "total_timesteps"), total_timesteps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_interval"), log_interval)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "tb_log_name"), tb_log_name)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "reset_num_timesteps"),
                        reset_num_timesteps,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "progress_bar"), progress_bar)?;
                    self.call_method(
                        ::pyo3::intern!(py, "learn"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load the model from a zip-file.
                Warning: ``load`` re-creates the model from scratch, it does not update it in-place!
                For an in-place load use ``set_parameters`` instead.

                :param path: path to the file (or a file-like) where to
                    load the agent from
                :param env: the new environment to run the loaded model on
                    (can be None if you only need prediction from a trained model) has priority over any saved environment
                :param device: Device on which the code should run.
                :param custom_objects: Dictionary of objects to replace
                    upon loading. If a variable is present in this dictionary as a
                    key, it will not be deserialized and the corresponding item
                    will be used instead. Similar to custom_objects in
                    ``keras.models.load_model``. Useful when you have an object in
                    file that can not be deserialized.
                :param print_system_info: Whether to print system info from the saved model
                    and the current system info (useful to debug loading issues)
                :param force_reset: Force call to ``reset()`` before training
                    to avoid unexpected behavior.
                    See https://github.com/DLR-RM/stable-baselines3/issues/597
                :param kwargs: extra arguments to change the model when loading
                :return: new model instance with loaded parameters
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &std::path::Path,
                    env: &'py ::pyo3::types::PyAny,
                    device: &'py ::pyo3::types::PyAny,
                    custom_objects: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    print_system_info: bool,
                    force_reset: bool,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = kwargs;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "custom_objects"), custom_objects)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "print_system_info"), print_system_info)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "force_reset"), force_reset)?;
                    py.import(::pyo3::intern!(
                        py,
                        "sb3_contrib.ppo_recurrent.ppo_recurrent"
                    ))?
                    .getattr(::pyo3::intern!(py, "RecurrentPPO"))?
                    .call_method(
                        ::pyo3::intern!(py, "load"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                ///Getter for the logger object.
                pub fn logger<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "logger"))?.extract()
                }
                ///Getter for the `policy_aliases` attribute
                pub fn policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                    self.getattr(::pyo3::intern!(py, "policy_aliases"))?
                        .extract()
                }
                ///Setter for the `policy_aliases` attribute
                pub fn set_policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "policy_aliases"), value)?;
                    Ok(())
                }
                /**
                Update policy using the currently gathered rollout buffer.
                */
                pub fn train<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.call_method0(::pyo3::intern!(py, "train"))?.extract()
                }
            }
        }
    }
    ///
    pub mod ars {
        pub use self::ars::ARS;
        pub use self::policies::ARSLinearPolicy as LinearPolicy;
        pub use self::policies::ARSPolicy as MlpPolicy;
        ///
        pub mod ars {
            /**
            Augmented Random Search: https://arxiv.org/abs/1803.07055

            Original implementation: https://github.com/modestyachts/ARS
            C++/Cuda Implementation: https://github.com/google-research/tiny-differentiable-simulator/
            150 LOC Numpy Implementation: https://github.com/alexis-jacq/numpy_ARS/blob/master/asr.py

            :param policy: The policy to train, can be an instance of ``ARSPolicy``, or a string from ["LinearPolicy", "MlpPolicy"]
            :param env: The environment to train on, may be a string if registered with gym
            :param n_delta: How many random perturbations of the policy to try at each update step.
            :param n_top: How many of the top delta to use in each update step. Default is n_delta
            :param learning_rate: Float or schedule for the step size
            :param delta_std: Float or schedule for the exploration noise
            :param zero_policy: Boolean determining if the passed policy should have it's weights zeroed before training.
            :param alive_bonus_offset: Constant added to the reward at each step, used to cancel out alive bonuses.
            :param n_eval_episodes: Number of episodes to evaluate each candidate.
            :param policy_kwargs: Keyword arguments to pass to the policy on creation
            :param stats_window_size: Window size for the rollout logging, specifying the number of episodes to average
                the reported success rate, mean episode length, and mean reward over
            :param tensorboard_log: String with the directory to put tensorboard logs:
            :param seed: Random seed for the training
            :param verbose: Verbosity level: 0 no output, 1 info, 2 debug
            :param device: Torch device to use for training, defaults to "cpu"
            :param _init_setup_model: Whether or not to build the network at the creation of the instance
            */
            #[repr(transparent)]
            pub struct ARS(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(ARS);
            ::pyo3::pyobject_native_type_info!(
                ARS,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.ars.ars.ARS")
            );
            ::pyo3::pyobject_native_type_extract!(ARS);
            #[automatically_derived]
            impl ARS {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    policy: &'py ::pyo3::types::PyAny,
                    env: &'py ::pyo3::types::PyAny,
                    n_delta: i64,
                    n_top: ::std::option::Option<i64>,
                    learning_rate: &'py ::pyo3::types::PyAny,
                    delta_std: &'py ::pyo3::types::PyAny,
                    zero_policy: bool,
                    alive_bonus_offset: f64,
                    n_eval_episodes: i64,
                    policy_kwargs: ::std::option::Option<&'py ::pyo3::types::PyDict>,
                    stats_window_size: i64,
                    tensorboard_log: ::std::option::Option<::std::string::String>,
                    seed: ::std::option::Option<i64>,
                    verbose: i64,
                    device: &'py ::pyo3::types::PyAny,
                    _init_setup_model: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "policy"), policy)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_delta"), n_delta)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "n_top"), n_top)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "learning_rate"), learning_rate)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "delta_std"), delta_std)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "zero_policy"), zero_policy)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "alive_bonus_offset"),
                        alive_bonus_offset,
                    )?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "n_eval_episodes"), n_eval_episodes)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "policy_kwargs"), policy_kwargs)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "stats_window_size"), stats_window_size)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "tensorboard_log"), tensorboard_log)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "seed"), seed)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "verbose"), verbose)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "_init_setup_model"), _init_setup_model)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.ars"))?
                        .getattr(::pyo3::intern!(py, "ARS"))?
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
                /**
                Evaluate each candidate.

                :param candidate_weights: The candidate weights to be evaluated.
                :param callback: Callback that will be called at each step
                    (or after evaluation in the multiprocess version)
                :param async_eval: The object for asynchronous evaluation of candidates.
                :return: The episodic return for each candidate.
                */
                pub fn evaluate_candidates<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    candidate_weights: &'py ::pyo3::types::PyAny,
                    callback: &'py ::pyo3::types::PyAny,
                    async_eval: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "candidate_weights"), candidate_weights)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "async_eval"), async_eval)?;
                    self.call_method(
                        ::pyo3::intern!(py, "evaluate_candidates"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Return a trained model.

                :param total_timesteps: The total number of samples (env steps) to train on
                :param callback: callback(s) called at every step with state of the algorithm.
                :param log_interval: The number of timesteps before logging.
                :param tb_log_name: the name of the run for TensorBoard logging
                :param reset_num_timesteps: whether or not to reset the current timestep number (used in logging)
                :param async_eval: The object for asynchronous evaluation of candidates.
                :param progress_bar: Display a progress bar using tqdm and rich.
                :return: the trained model
                */
                pub fn learn<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    total_timesteps: i64,
                    callback: &'py ::pyo3::types::PyAny,
                    log_interval: i64,
                    tb_log_name: &str,
                    reset_num_timesteps: bool,
                    async_eval: ::std::option::Option<&'py ::pyo3::types::PyAny>,
                    progress_bar: bool,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "total_timesteps"), total_timesteps)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "callback"), callback)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "log_interval"), log_interval)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "tb_log_name"), tb_log_name)?;
                    __internal_kwargs.set_item(
                        ::pyo3::intern!(py, "reset_num_timesteps"),
                        reset_num_timesteps,
                    )?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "async_eval"), async_eval)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "progress_bar"), progress_bar)?;
                    self.call_method(
                        ::pyo3::intern!(py, "learn"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load the model from a zip-file.
                Warning: ``load`` re-creates the model from scratch, it does not update it in-place!
                For an in-place load use ``set_parameters`` instead.

                :param path: path to the file (or a file-like) where to
                    load the agent from
                :param env: the new environment to run the loaded model on
                    (can be None if you only need prediction from a trained model) has priority over any saved environment
                :param device: Device on which the code should run.
                :param custom_objects: Dictionary of objects to replace
                    upon loading. If a variable is present in this dictionary as a
                    key, it will not be deserialized and the corresponding item
                    will be used instead. Similar to custom_objects in
                    ``keras.models.load_model``. Useful when you have an object in
                    file that can not be deserialized.
                :param print_system_info: Whether to print system info from the saved model
                    and the current system info (useful to debug loading issues)
                :param force_reset: Force call to ``reset()`` before training
                    to avoid unexpected behavior.
                    See https://github.com/DLR-RM/stable-baselines3/issues/597
                :param kwargs: extra arguments to change the model when loading
                :return: new model instance with loaded parameters
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &std::path::Path,
                    env: &'py ::pyo3::types::PyAny,
                    device: &'py ::pyo3::types::PyAny,
                    custom_objects: ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            &'py ::pyo3::types::PyAny,
                        >,
                    >,
                    print_system_info: bool,
                    force_reset: bool,
                    kwargs: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = kwargs;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "env"), env)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "custom_objects"), custom_objects)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "print_system_info"), print_system_info)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "force_reset"), force_reset)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.ars"))?
                        .getattr(::pyo3::intern!(py, "ARS"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///Getter for the logger object.
                pub fn logger<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "logger"))?.extract()
                }
                ///Getter for the `policy_aliases` attribute
                pub fn policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyDict> {
                    self.getattr(::pyo3::intern!(py, "policy_aliases"))?
                        .extract()
                }
                ///Setter for the `policy_aliases` attribute
                pub fn set_policy_aliases<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: &'py ::pyo3::types::PyDict,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "policy_aliases"), value)?;
                    Ok(())
                }
                ///
                pub fn set_parameters<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    load_path_or_dict: &'py ::pyo3::types::PyAny,
                    exact_match: bool,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "load_path_or_dict"), load_path_or_dict)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "exact_match"), exact_match)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    self.call_method(
                        ::pyo3::intern!(py, "set_parameters"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
            }
            pub use super::policies::ARSLinearPolicy as LinearPolicy;
            pub use super::policies::ARSPolicy;
            pub use super::policies::ARSPolicy as MlpPolicy;
        }
        ///
        pub mod policies {
            /**
            Linear policy network for ARS.

            :param observation_space: The observation space of the environment
            :param action_space: The action space of the environment
            :param with_bias: With or without bias on the output
            :param squash_output: For continuous actions, whether the output is squashed
                or not using a ``tanh()`` function. If not squashed with tanh the output will instead be clipped.
            */
            #[repr(transparent)]
            pub struct ARSLinearPolicy(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(ARSLinearPolicy);
            ::pyo3::pyobject_native_type_info!(
                ARSLinearPolicy,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.ars.policies.ARSLinearPolicy")
            );
            ::pyo3::pyobject_native_type_extract!(ARSLinearPolicy);
            #[automatically_derived]
            impl ARSLinearPolicy {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    with_bias: bool,
                    squash_output: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "with_bias"), with_bias)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "squash_output"), squash_output)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.policies"))?
                        .getattr(::pyo3::intern!(py, "ARSLinearPolicy"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.policies"))?
                        .getattr(::pyo3::intern!(py, "ARSLinearPolicy"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
            /**
            Policy network for ARS.

            :param observation_space: The observation space of the environment
            :param action_space: The action space of the environment
            :param net_arch: Network architecture, defaults to a 2 layers MLP with 64 hidden nodes.
            :param activation_fn: Activation function
            :param with_bias: If set to False, the layers will not learn an additive bias
            :param squash_output: For continuous actions, whether the output is squashed
                or not using a ``tanh()`` function. If not squashed with tanh the output will instead be clipped.
            */
            #[repr(transparent)]
            pub struct ARSPolicy(::pyo3::PyAny);
            ::pyo3::pyobject_native_type_named!(ARSPolicy);
            ::pyo3::pyobject_native_type_info!(
                ARSPolicy,
                ::pyo3::pyobject_native_static_type_object!(::pyo3::ffi::PyBaseObject_Type),
                ::std::option::Option::Some("sb3_contrib.ars.policies.ARSPolicy")
            );
            ::pyo3::pyobject_native_type_extract!(ARSPolicy);
            #[automatically_derived]
            impl ARSPolicy {
                ///
                pub fn new<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    observation_space: &'py ::pyo3::types::PyAny,
                    action_space: &'py ::pyo3::types::PyAny,
                    net_arch: ::std::option::Option<Vec<i64>>,
                    activation_fn: &'py ::pyo3::types::PyType,
                    with_bias: bool,
                    squash_output: bool,
                ) -> ::pyo3::PyResult<&'py Self> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "observation_space"), observation_space)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "action_space"), action_space)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "net_arch"), net_arch)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "activation_fn"), activation_fn)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "with_bias"), with_bias)?;
                    __internal_kwargs
                        .set_item(::pyo3::intern!(py, "squash_output"), squash_output)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.policies"))?
                        .getattr(::pyo3::intern!(py, "ARSPolicy"))?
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
                    self.call_method1(::pyo3::intern!(py, "_wrapped_call_impl"), __internal_args)?
                        .extract()
                }
                ///Getter for the `call_super_init` attribute
                pub fn call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "call_super_init"))?
                        .extract()
                }
                ///Setter for the `call_super_init` attribute
                pub fn set_call_super_init<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "call_super_init"), value)?;
                    Ok(())
                }
                /**Infer which device this policy lives on by inspecting its parameters.
                If it has no parameters, the 'cpu' device is used as a fallback.

                :return:*/
                pub fn device<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    self.getattr(::pyo3::intern!(py, "device"))?.extract()
                }
                ///Getter for the `dump_patches` attribute
                pub fn dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "dump_patches"))?.extract()
                }
                ///Setter for the `dump_patches` attribute
                pub fn set_dump_patches<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    value: bool,
                ) -> ::pyo3::PyResult<()> {
                    self.setattr(::pyo3::intern!(py, "dump_patches"), value)?;
                    Ok(())
                }
                ///
                pub fn forward<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                    obs: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "obs"), obs)?;
                    self.call_method(
                        ::pyo3::intern!(py, "forward"),
                        __internal_args,
                        Some(__internal_kwargs),
                    )?
                    .extract()
                }
                /**
                Load model from path.

                :param path:
                :param device: Device on which the policy should be loaded.
                :return:
                */
                pub fn load<'py>(
                    py: ::pyo3::marker::Python<'py>,
                    path: &str,
                    device: &'py ::pyo3::types::PyAny,
                ) -> ::pyo3::PyResult<&'py ::pyo3::types::PyAny> {
                    let __internal_args = ();
                    let __internal_kwargs = ::pyo3::types::PyDict::new(py);
                    __internal_kwargs.set_item(::pyo3::intern!(py, "path"), path)?;
                    __internal_kwargs.set_item(::pyo3::intern!(py, "device"), device)?;
                    py.import(::pyo3::intern!(py, "sb3_contrib.ars.policies"))?
                        .getattr(::pyo3::intern!(py, "ARSPolicy"))?
                        .call_method(
                            ::pyo3::intern!(py, "load"),
                            __internal_args,
                            Some(__internal_kwargs),
                        )?
                        .extract()
                }
                ///(bool) Getter for squash_output.
                pub fn squash_output<'py>(
                    &'py self,
                    py: ::pyo3::marker::Python<'py>,
                ) -> ::pyo3::PyResult<bool> {
                    self.getattr(::pyo3::intern!(py, "squash_output"))?
                        .extract()
                }
            }
        }
    }
}
