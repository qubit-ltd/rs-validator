// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Strict, one-pass decoding of named validator parameters.

use std::fmt;

use super::BindError;
use super::BindErrorKind;
use crate::NamedValidationArgument;
use crate::ValidationArgument;

/// Reads declared arguments exactly once while rejecting duplicates, unknown
/// names, and lossy numeric conversions.
///
/// A present parameter can be read at most once. A typed read consumes the
/// parameter before decoding it, so type and range errors also complete that
/// parameter's consumption. Call [`Self::finish`] to reject parameters that
/// were never read.
///
/// # Type Parameters
///
/// - `'a`: Lifetime shared by the declared parameter names and borrowed values.
///
/// # Examples
///
/// ```
/// use qubit_validator::ArgumentReader;
/// use qubit_validator::NamedValidationArgument;
/// use qubit_validator::ValidationArgument;
///
/// let arguments = [NamedValidationArgument::new(
///     "limit",
///     ValidationArgument::Unsigned(10),
/// )];
/// let mut reader = ArgumentReader::new(&arguments)?;
/// assert_eq!(reader.required_u32("limit")?, 10);
/// reader.finish()?;
/// # Ok::<(), qubit_validator::BindError>(())
/// ```
pub struct ArgumentReader<'a> {
    /// Declared parameters in caller-provided order.
    args: &'a [NamedValidationArgument<'a>],
    /// Per-parameter flags recording successful or failed read attempts.
    consumed: Vec<bool>,
}

impl<'a> ArgumentReader<'a> {
    /// Creates a reader and checks for duplicate parameter names.
    ///
    /// # Parameters
    ///
    /// - `args`: Declared parameters to read, in caller-provided order.
    ///
    /// # Returns
    ///
    /// A reader that tracks consumption of each declared parameter.
    ///
    /// # Errors
    ///
    /// Returns `DuplicateParameter` when a name occurs more than once.
    pub fn new(args: &'a [NamedValidationArgument<'a>]) -> Result<Self, BindError> {
        for (index, argument) in args.iter().enumerate() {
            if args[..index].iter().any(|previous| previous.name() == argument.name()) {
                return Err(BindError::new(BindErrorKind::DuplicateParameter).with_parameter(argument.name()));
            }
        }
        Ok(Self {
            args,
            consumed: vec![false; args.len()],
        })
    }

    /// Reads a required argument once without decoding its value.
    ///
    /// The caller is responsible for checking the returned variant's type and
    /// any domain-specific constraints. A successful read consumes the
    /// argument.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the required parameter.
    ///
    /// # Returns
    ///
    /// The parameter's value without decoding its variant.
    ///
    /// # Errors
    ///
    /// Returns `MissingParameter` when the name is absent, or
    /// `ParameterAlreadyConsumed` when the argument was previously read.
    #[inline]
    pub fn required_argument(&mut self, name: &str) -> Result<ValidationArgument<'a>, BindError> {
        self.take(name)
    }

    /// Reads a present optional argument once without decoding its value.
    ///
    /// A present argument is consumed, so a second read is rejected. An
    /// absent argument is not consumed and can be queried again.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the optional parameter.
    ///
    /// # Returns
    ///
    /// Returns `Some` with the original argument when present, or `None` when
    /// absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the present parameter was
    /// previously read. The error includes the parameter name.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_validator::{ArgumentReader, NamedValidationArgument, ValidationArgument};
    ///
    /// let arguments = [NamedValidationArgument::new("limit", ValidationArgument::Unsigned(10))];
    /// let mut reader = ArgumentReader::new(&arguments)?;
    /// assert_eq!(reader.optional_argument("limit")?, Some(ValidationArgument::Unsigned(10)));
    /// reader.finish()?;
    /// # Ok::<(), qubit_validator::BindError>(())
    /// ```
    #[inline]
    pub fn optional_argument(&mut self, name: &str) -> Result<Option<ValidationArgument<'a>>, BindError> {
        self.take_optional(name)
    }

    /// Reads a required unsigned 32-bit integer once.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the required integer parameter.
    ///
    /// # Returns
    ///
    /// The decoded `u32` value.
    ///
    /// # Errors
    ///
    /// Returns `MissingParameter` when the parameter is absent,
    /// `ParameterAlreadyConsumed` when it was previously read,
    /// `ParameterTypeMismatch` when it is not an integer, or
    /// `ParameterOutOfRange` when its value cannot be represented as a `u32`.
    #[inline]
    pub fn required_u32(&mut self, name: &str) -> Result<u32, BindError> {
        self.u32_value(name, true).map(|value| value.expect("required value"))
    }

    /// Reads an optional unsigned 32-bit integer once.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the optional integer parameter.
    ///
    /// # Returns
    ///
    /// Returns `Some` with the decoded value when the parameter is present,
    /// or `None` when it is absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the present parameter was
    /// previously read, `ParameterTypeMismatch` when it is not an integer, or
    /// `ParameterOutOfRange` when its value cannot be represented as a `u32`.
    #[inline]
    pub fn optional_u32(&mut self, name: &str) -> Result<Option<u32>, BindError> {
        self.u32_value(name, false)
    }

    /// Reads an optional platform-sized unsigned integer once.
    ///
    /// The representable range depends on the target architecture, commonly
    /// 32 or 64 bits.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the optional integer parameter.
    ///
    /// # Returns
    ///
    /// Returns `Some` with the decoded value when the parameter is present,
    /// or `None` when it is absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the present parameter was
    /// previously read, `ParameterTypeMismatch` when it is not an integer, or
    /// `ParameterOutOfRange` when it is negative or cannot be represented as
    /// a `usize`. Each error includes the parameter name.
    pub fn optional_usize(&mut self, name: &str) -> Result<Option<usize>, BindError> {
        let Some(value) = self.take_optional(name)? else {
            return Ok(None);
        };
        let converted = match value {
            ValidationArgument::Unsigned(value) => usize::try_from(value),
            ValidationArgument::Integer(value) if value >= 0 => usize::try_from(value as u128),
            ValidationArgument::Integer(_) => return Err(Self::range_error(name)),
            _ => return Err(Self::type_error(name)),
        };
        converted.map(Some).map_err(|_| Self::range_error(name))
    }

    /// Reads a required string argument once.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the required string parameter.
    ///
    /// # Returns
    ///
    /// The borrowed string value.
    ///
    /// # Errors
    ///
    /// Returns `MissingParameter` when the parameter is absent,
    /// `ParameterAlreadyConsumed` when it was previously read, or
    /// `ParameterTypeMismatch` when it is not a string.
    pub fn required_str(&mut self, name: &str) -> Result<&'a str, BindError> {
        match self.take(name)? {
            ValidationArgument::String(value) => Ok(value),
            _ => Err(Self::type_error(name)),
        }
    }

    /// Reads an optional string argument once without allocating.
    ///
    /// The returned string borrows the value supplied when this reader was
    /// created. A missing parameter is not consumed and can be queried again.
    /// A present parameter is consumed before its type is checked, including
    /// when the value has the wrong type.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the optional string parameter.
    ///
    /// # Returns
    ///
    /// Returns `Some` with the original borrowed string when the parameter is
    /// present, or `None` when it is absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the present parameter was
    /// previously read, or `ParameterTypeMismatch` when its value is not a
    /// string. Both errors include the parameter name. A failed read consumes
    /// the present parameter; callers must propagate the error instead of
    /// continuing with other reads.
    pub fn optional_str(&mut self, name: &str) -> Result<Option<&'a str>, BindError> {
        let Some(value) = self.take_optional(name)? else {
            return Ok(None);
        };
        match value {
            ValidationArgument::String(value) => Ok(Some(value)),
            _ => Err(Self::type_error(name)),
        }
    }

    /// Reads an optional boolean argument once.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the optional boolean parameter.
    ///
    /// # Returns
    ///
    /// Returns `Some` with the boolean when the parameter is present, or
    /// `None` when it is absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the present parameter was
    /// previously read or `ParameterTypeMismatch` when it is not a boolean.
    pub fn optional_bool(&mut self, name: &str) -> Result<Option<bool>, BindError> {
        let Some(value) = self.take_optional(name)? else {
            return Ok(None);
        };
        match value {
            ValidationArgument::Bool(value) => Ok(Some(value)),
            _ => Err(Self::type_error(name)),
        }
    }

    /// Rejects every argument which was not consumed by a typed reader.
    ///
    /// # Returns
    ///
    /// `Ok(())` when every declared argument was consumed.
    ///
    /// # Errors
    ///
    /// Returns `UnknownParameter` for the first argument that was never read.
    pub fn finish(&self) -> Result<(), BindError> {
        if let Some((_index, argument)) = self.args.iter().enumerate().find(|(index, _)| !self.consumed[*index]) {
            return Err(BindError::new(BindErrorKind::UnknownParameter).with_parameter(argument.name()));
        }
        Ok(())
    }

    /// Reads and converts an optional or required unsigned 32-bit parameter.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the parameter to read.
    /// - `required`: Whether absence should produce `MissingParameter`.
    fn u32_value(&mut self, name: &str, required: bool) -> Result<Option<u32>, BindError> {
        let Some(value) = self.take_optional(name)? else {
            if required {
                return Err(BindError::new(BindErrorKind::MissingParameter).with_parameter(name));
            }
            return Ok(None);
        };
        let value = match value {
            ValidationArgument::Unsigned(value) => u32::try_from(value),
            ValidationArgument::Integer(value) if value >= 0 => u32::try_from(value as u128),
            ValidationArgument::Integer(_) => {
                return Err(Self::range_error(name));
            }
            _ => return Err(Self::type_error(name)),
        }
        .map_err(|_| Self::range_error(name))?;
        Ok(Some(value))
    }

    /// Takes a present parameter once, or returns `None` when it is absent.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the parameter to find and consume.
    ///
    /// # Returns
    ///
    /// `Some` with the parameter value when present, or `None` when absent.
    ///
    /// # Errors
    ///
    /// Returns `ParameterAlreadyConsumed` when the parameter was already read.
    fn take_optional(&mut self, name: &str) -> Result<Option<ValidationArgument<'a>>, BindError> {
        let Some(index) = self.args.iter().position(|argument| argument.name() == name) else {
            return Ok(None);
        };
        if self.consumed[index] {
            return Err(BindError::new(BindErrorKind::ParameterAlreadyConsumed).with_parameter(name));
        }
        self.consumed[index] = true;
        Ok(Some(self.args[index].value()))
    }

    /// Takes a required parameter once.
    ///
    /// # Parameters
    ///
    /// - `name`: Name of the required parameter.
    ///
    /// # Returns
    ///
    /// The parameter value.
    ///
    /// # Errors
    ///
    /// Returns `MissingParameter` when absent or `ParameterAlreadyConsumed`
    /// when previously read.
    fn take(&mut self, name: &str) -> Result<ValidationArgument<'a>, BindError> {
        self.take_optional(name)?
            .ok_or_else(|| BindError::new(BindErrorKind::MissingParameter).with_parameter(name))
    }

    /// Builds a type-mismatch error without retaining the rejected value.
    ///
    /// # Parameters
    ///
    /// - `name`: Name to attach to the error.
    ///
    /// # Returns
    ///
    /// A `ParameterTypeMismatch` error for `name`.
    #[inline]
    fn type_error(name: &str) -> BindError {
        BindError::new(BindErrorKind::ParameterTypeMismatch).with_parameter(name)
    }

    /// Builds a range error without retaining the rejected value.
    ///
    /// # Parameters
    ///
    /// - `name`: Name to attach to the error.
    ///
    /// # Returns
    ///
    /// A `ParameterOutOfRange` error for `name`.
    #[inline]
    fn range_error(name: &str) -> BindError {
        BindError::new(BindErrorKind::ParameterOutOfRange).with_parameter(name)
    }
}

impl fmt::Debug for ArgumentReader<'_> {
    /// Formats only the parameter count so argument names and values stay
    /// private.
    ///
    /// # Parameters
    ///
    /// - `formatter`: Formatter that receives the redacted debug
    ///   representation.
    ///
    /// # Returns
    ///
    /// The formatter's result.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ArgumentReader")
            .field("argument_count", &self.args.len())
            .finish()
    }
}
