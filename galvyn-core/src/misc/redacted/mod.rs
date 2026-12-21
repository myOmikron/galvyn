//! New-types to hide values from logs

use std::borrow::Cow;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ops::DerefMut;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::panic::resume_unwind;

use schemars::JsonSchema;
use schemars::SchemaGenerator;
use schemars::schema::Schema;

pub use self::config::After;
pub use self::config::Fully;
use crate::misc::redacted::serde_impls::TRACING_SERIALIZE;

pub mod config;
mod rorm_impl;
mod serde_impls;
mod std_impls;

/// New-type which wraps a sensitive value to hide it from logs.
///
/// # Why
///
/// This is useful to mark sensitive values in the typesystem and prevent accidental leaks to logging.
///
/// A sensitive value might for example be a secret or a person's data protected by law.
///
/// # How
///
/// This type overwrite traits commonly used for logging of any nature.
///
/// At the moment it overwrites:
/// - [`std::fmt::Debug`]
/// - [`std::fmt::Display`]
/// - [`serde::Serialize`] (when used to produce a JSON representation for logging)
pub struct Redacted<T, Config = Fully> {
    /// The protected sensitive value
    ///
    /// This field is public but has a very explicit name.
    /// Accessing it is not directly dangerous but should be done with care, not to leak it.
    ///
    /// # Don't:
    ///
    /// ```rust
    /// # use galvyn_core::misc::redacted::Redacted;
    /// #
    /// let secret = Redacted::new("very secret");
    /// println!("{}", secret.sensitive); // Leak to stdout
    /// ```
    ///
    /// # Do:
    ///
    /// ```rust
    /// # use galvyn_core::misc::redacted::Redacted;
    /// #
    /// let secret = Redacted::new("very secret");
    /// is_valid(&secret.sensitive); // Check the actual value
    /// // Of course, `is_valid` should not leak the secret either.
    /// // Ideally you carry the `Redacted` type through your code as long as possible.
    /// ```
    pub sensitive: T,
    config: PhantomData<Config>,
}

impl<T, Config> Redacted<T, Config>
where
    Config: config::RedactionConfig,
{
    /// Wraps a `value` to redact its `Debug` and `Display` (and more) implementations.
    ///
    /// What trait is redacted to what degree is subject to the generic `Config`.
    pub const fn new(value: T) -> Self {
        Self {
            sensitive: value,
            config: PhantomData,
        }
    }

    /// Converts from `&Redacted<T>` to `Redacted<&T>`
    pub const fn as_ref(&self) -> Redacted<&T, Config> {
        Redacted::new(&self.sensitive)
    }

    /// Converts from `&mut Redacted<T>` to `Redacted<&mut T>`
    pub const fn as_mut(&mut self) -> Redacted<&mut T, Config> {
        Redacted::new(&mut self.sensitive)
    }

    /// Converts from `&Redacted<T>` to `Redacted<&T::Target>`
    pub fn as_deref(&self) -> Redacted<&T::Target, Config>
    where
        T: Deref,
    {
        Redacted::new(&self.sensitive)
    }

    /// Converts from `&mut Redacted<T>` to `Redacted<&mut T::Target>`
    pub fn as_deref_mut(&mut self) -> Redacted<&mut T::Target, Config>
    where
        T: DerefMut,
    {
        Redacted::new(&mut self.sensitive)
    }
}

impl Redacted<()> {
    /// Use `RedactionConfig.tracing_serialize` instead of `RedactionConfig.serialize` for the body of a closure.
    ///
    /// This function is probably not want you are looking for.
    pub fn with_tracing_serialize<R>(f: impl FnOnce() -> R) -> R {
        TRACING_SERIALIZE.set(true);
        let result = catch_unwind(AssertUnwindSafe(f));
        TRACING_SERIALIZE.set(false);
        match result {
            Ok(x) => x,
            Err(x) => resume_unwind(x),
        }
    }
}

impl<T: JsonSchema> JsonSchema for Redacted<T> {
    fn is_referenceable() -> bool {
        T::is_referenceable()
    }

    fn schema_id() -> Cow<'static, str> {
        T::schema_id()
    }

    fn schema_name() -> String {
        T::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        T::json_schema(generator)
    }
}
