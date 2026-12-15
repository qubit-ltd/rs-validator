// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::sync::Arc;

use qubit_validator::ArgumentReader;
use qubit_validator::BindError;
use qubit_validator::BoundValidationContext;
use qubit_validator::BoundValidator;
use qubit_validator::DependencySpec;
use qubit_validator::ExecutionError;
use qubit_validator::ExecutionErrorKind;
use qubit_validator::InputType;
use qubit_validator::NamedValidationDependency;
use qubit_validator::PreparedOutcome;
use qubit_validator::PreparedValidator;
use qubit_validator::ValidationOutcome;
use qubit_validator::ValidationPath;
use qubit_validator::ValidationValue;
use qubit_validator::ValidatorDescriptor;
use qubit_validator::ValidatorId;
use qubit_validator::ValidatorSignature;
use qubit_validator::prepare_text_with_context;

struct ValidAdapter;

impl PreparedValidator for ValidAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }
    fn dependency_specs(&self) -> &'static [DependencySpec] {
        DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        _: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        Ok(PreparedOutcome::Valid)
    }
}

fn prepare_valid(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(ValidAdapter))
}

static DEPENDENCIES: &[DependencySpec] = &[
    DependencySpec::new("minimum", InputType::of::<u64>(), false),
    DependencySpec::new("maximum", InputType::of::<u64>(), false),
];
static SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(InputType::Text, DEPENDENCIES, prepare_valid)];
static DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(SIGNATURES);
const RULE_ID: ValidatorId = ValidatorId::new("test.dependency_contract");

fn prepare_must_not_execute(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(prepare_text_with_context(DEPENDENCIES, |_, _| {
        panic!("dependency validation must reject the call before adapter execution")
    }))
}

static MUST_NOT_EXECUTE_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    DEPENDENCIES,
    prepare_must_not_execute,
)];
static MUST_NOT_EXECUTE_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(MUST_NOT_EXECUTE_SIGNATURES);

struct OrderedTextAdapter;

impl PreparedValidator for OrderedTextAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }
    fn dependency_specs(&self) -> &'static [DependencySpec] {
        TEXT_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        assert_eq!(context.text(0)?, "first value");
        assert_eq!(context.text(1)?, "second value");
        assert_eq!(
            context.dependency_path(0)?,
            &ValidationPath::root().with_field("first_value")
        );
        assert_eq!(
            context.dependency_path(1)?,
            &ValidationPath::root().with_field("second_value")
        );
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_ordered_text(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(OrderedTextAdapter))
}

struct RootFirstTextAdapter;

impl PreparedValidator for RootFirstTextAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        TEXT_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        assert_eq!(context.text(0)?, "first value");
        assert_eq!(context.text(1)?, "second value");
        assert_eq!(context.dependency_path(0)?, &ValidationPath::root());
        assert_eq!(
            context.dependency_path(1)?,
            &ValidationPath::root().with_field("second_value")
        );
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_root_first_text(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(RootFirstTextAdapter))
}

static TEXT_DEPENDENCIES: &[DependencySpec] = &[
    DependencySpec::new("first", InputType::Text, false),
    DependencySpec::new("second", InputType::Text, false),
];
static TEXT_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    TEXT_DEPENDENCIES,
    prepare_ordered_text,
)];
static TEXT_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(TEXT_SIGNATURES);
static ROOT_FIRST_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    TEXT_DEPENDENCIES,
    prepare_root_first_text,
)];
static ROOT_FIRST_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(ROOT_FIRST_SIGNATURES);

struct NineSlotAdapter;

impl PreparedValidator for NineSlotAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        NINE_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        for index in 0..9 {
            assert_eq!(*context.typed::<u64>(index)?, index as u64);
            assert_eq!(context.dependency_path(index)?, &ValidationPath::root());
        }
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_nine_slot(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(NineSlotAdapter))
}

static NINE_DEPENDENCIES: &[DependencySpec] = &[
    DependencySpec::new("d0", InputType::of::<u64>(), false),
    DependencySpec::new("d1", InputType::of::<u64>(), false),
    DependencySpec::new("d2", InputType::of::<u64>(), false),
    DependencySpec::new("d3", InputType::of::<u64>(), false),
    DependencySpec::new("d4", InputType::of::<u64>(), false),
    DependencySpec::new("d5", InputType::of::<u64>(), false),
    DependencySpec::new("d6", InputType::of::<u64>(), false),
    DependencySpec::new("d7", InputType::of::<u64>(), false),
    DependencySpec::new("d8", InputType::of::<u64>(), false),
];
static NINE_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    NINE_DEPENDENCIES,
    prepare_nine_slot,
)];
static NINE_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(NINE_SIGNATURES);

struct NinePathAdapter;

impl PreparedValidator for NinePathAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        NINE_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        for index in 0..9 {
            assert_eq!(*context.typed::<u64>(index)?, index as u64);
            let expected_path = match index {
                0 => nine_path_zero(),
                8 => nine_path_eight(),
                _ => ValidationPath::root(),
            };
            assert_eq!(context.dependency_path(index)?, &expected_path);
        }
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_nine_path(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(NinePathAdapter))
}

fn nine_path_zero() -> ValidationPath {
    ValidationPath::root().with_field("nine_path_zero")
}

fn nine_path_eight() -> ValidationPath {
    ValidationPath::root().with_field("nine_path_eight")
}

static NINE_PATH_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    NINE_DEPENDENCIES,
    prepare_nine_path,
)];
static NINE_PATH_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(NINE_PATH_SIGNATURES);

struct NoDependencyAdapter;

impl PreparedValidator for NoDependencyAdapter {
    fn input_type(&self) -> InputType {
        InputType::of::<String>()
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        &[]
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        _: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        Ok(PreparedOutcome::valid())
    }
}

struct PathErrorAdapter;

impl PreparedValidator for PathErrorAdapter {
    fn input_type(&self) -> InputType {
        InputType::of::<String>()
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        &[]
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        _: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        Err(ExecutionError::new(ExecutionErrorKind::ExternalFailure)
            .with_path(ValidationPath::root().with_field("nested")))
    }
}

struct DependencyErrorAdapter;

impl PreparedValidator for DependencyErrorAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        SINGLE_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        Err(ExecutionError::new(ExecutionErrorKind::ExternalFailure)
            .with_dependency("item")
            .with_path(context.dependency_path(0)?.clone()))
    }
}

fn prepare_dependency_error_adapter(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(DependencyErrorAdapter))
}

struct SingleTextAdapter;

impl PreparedValidator for SingleTextAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        SINGLE_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        assert_eq!(context.text(0)?, "dependency value");
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_single_text(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(SingleTextAdapter))
}

static SINGLE_DEPENDENCIES: &[DependencySpec] = &[DependencySpec::new("item", InputType::Text, false)];
static SINGLE_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    SINGLE_DEPENDENCIES,
    prepare_single_text,
)];
static SINGLE_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(SINGLE_SIGNATURES);

fn assert_named_binding_error(error: &ExecutionError, kind: ExecutionErrorKind, dependency: &str) {
    assert_eq!(error.kind(), kind);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some(dependency));
    assert_eq!(error.path(), &ValidationPath::root());
}

fn prepare_single_must_not_execute(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(prepare_text_with_context(SINGLE_DEPENDENCIES, |_, _| {
        panic!("invalid named binding reached prepared validator")
    }))
}

static SINGLE_MUST_NOT_EXECUTE_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    SINGLE_DEPENDENCIES,
    prepare_single_must_not_execute,
)];
static SINGLE_MUST_NOT_EXECUTE_DESCRIPTOR: ValidatorDescriptor =
    ValidatorDescriptor::new(SINGLE_MUST_NOT_EXECUTE_SIGNATURES);

static EIGHT_DEPENDENCIES: &[DependencySpec] = &[
    DependencySpec::new("d0", InputType::of::<u64>(), false),
    DependencySpec::new("d1", InputType::of::<u64>(), false),
    DependencySpec::new("d2", InputType::of::<u64>(), false),
    DependencySpec::new("d3", InputType::of::<u64>(), false),
    DependencySpec::new("d4", InputType::of::<u64>(), false),
    DependencySpec::new("d5", InputType::of::<u64>(), false),
    DependencySpec::new("d6", InputType::of::<u64>(), false),
    DependencySpec::new("d7", InputType::of::<u64>(), false),
];

struct EightSlotAdapter {
    mixed_paths: bool,
}

impl PreparedValidator for EightSlotAdapter {
    fn input_type(&self) -> InputType {
        InputType::Text
    }

    fn dependency_specs(&self) -> &'static [DependencySpec] {
        EIGHT_DEPENDENCIES
    }

    fn validate(
        &self,
        _: ValidationValue<'_>,
        context: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        for index in 0..8 {
            assert_eq!(*context.typed::<u64>(index)?, index as u64);
            let expected_path = match (self.mixed_paths, index) {
                (true, 0) => ValidationPath::root().with_field("slot_zero"),
                (true, 7) => ValidationPath::root().with_field("slot_seven"),
                _ => ValidationPath::root(),
            };
            assert_eq!(context.dependency_path(index)?, &expected_path);
        }
        Ok(PreparedOutcome::valid())
    }
}

fn prepare_eight_slots(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(EightSlotAdapter { mixed_paths: false }))
}

fn prepare_eight_slots_with_paths(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(Arc::new(EightSlotAdapter { mixed_paths: true }))
}

static EIGHT_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    EIGHT_DEPENDENCIES,
    prepare_eight_slots,
)];
static EIGHT_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(EIGHT_SIGNATURES);
static EIGHT_PATH_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    EIGHT_DEPENDENCIES,
    prepare_eight_slots_with_paths,
)];
static EIGHT_PATH_DESCRIPTOR: ValidatorDescriptor = ValidatorDescriptor::new(EIGHT_PATH_SIGNATURES);

fn prepare_nine_must_not_execute(_reader: &mut ArgumentReader<'_>) -> Result<Arc<dyn PreparedValidator>, BindError> {
    Ok(prepare_text_with_context(NINE_DEPENDENCIES, |_, _| {
        panic!("invalid named binding reached prepared validator")
    }))
}

static NINE_MUST_NOT_EXECUTE_SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
    InputType::Text,
    NINE_DEPENDENCIES,
    prepare_nine_must_not_execute,
)];
static NINE_MUST_NOT_EXECUTE_DESCRIPTOR: ValidatorDescriptor =
    ValidatorDescriptor::new(NINE_MUST_NOT_EXECUTE_SIGNATURES);

#[test]
fn test_validate_named_single_slot_duplicate_is_rejected_before_execution() {
    let bound = SINGLE_MUST_NOT_EXECUTE_DESCRIPTOR
        .bind(RULE_ID, 0, &[])
        .expect("single-slot signature binds");
    let value = NamedValidationDependency::new("item", ValidationValue::Text("value"));
    let error = bound
        .validate_named(ValidationValue::Text("target"), &[value, value])
        .expect_err("duplicate single-slot binding is rejected before execution");
    assert_named_binding_error(&error, ExecutionErrorKind::DuplicateDependencyBinding, "item");
}

#[test]
fn test_validate_named_single_slot_unknown_is_rejected_before_execution() {
    let bound = SINGLE_MUST_NOT_EXECUTE_DESCRIPTOR
        .bind(RULE_ID, 0, &[])
        .expect("single-slot signature binds");
    let valid = NamedValidationDependency::new("item", ValidationValue::Text("value"));
    let unknown = NamedValidationDependency::new("unknown", ValidationValue::Text("value"));
    let error = bound
        .validate_named(ValidationValue::Text("target"), &[valid, unknown])
        .expect_err("unknown single-slot binding is rejected before execution");
    assert_named_binding_error(&error, ExecutionErrorKind::UnknownDependencyBinding, "unknown");
}

fn eight_slot_inputs(numbers: &[u64; 8]) -> [NamedValidationDependency<'_>; 8] {
    std::array::from_fn(|index| {
        let slot = 7 - index;
        NamedValidationDependency::new(EIGHT_DEPENDENCIES[slot].name(), ValidationValue::Typed(&numbers[slot]))
    })
}

#[test]
fn test_validate_named_reorders_eight_dependencies_without_paths() {
    let bound = EIGHT_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let numbers: [u64; 8] = std::array::from_fn(|index| index as u64);
    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &eight_slot_inputs(&numbers))
            .expect("eight named dependencies are reordered by signature"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_reorders_eight_dependencies_with_mixed_paths() {
    let bound = EIGHT_PATH_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let numbers: [u64; 8] = std::array::from_fn(|index| index as u64);
    let path_zero = ValidationPath::root().with_field("slot_zero");
    let path_seven = ValidationPath::root().with_field("slot_seven");
    let dependencies: [NamedValidationDependency<'_>; 8] = std::array::from_fn(|index| {
        let slot = 7 - index;
        let dependency =
            NamedValidationDependency::new(EIGHT_DEPENDENCIES[slot].name(), ValidationValue::Typed(&numbers[slot]));
        match slot {
            0 => dependency.with_path(&path_zero),
            7 => dependency.with_path(&path_seven),
            _ => dependency,
        }
    });
    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &dependencies)
            .expect("eight named dependencies preserve mixed paths"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_nine_slot_duplicate_unknown_and_missing_are_rejected_before_execution() {
    let bound = NINE_MUST_NOT_EXECUTE_DESCRIPTOR
        .bind(RULE_ID, 0, &[])
        .expect("nine-slot signature binds");
    let numbers: [u64; 9] = std::array::from_fn(|index| index as u64);
    let valid: [NamedValidationDependency<'_>; 9] = std::array::from_fn(|index| {
        NamedValidationDependency::new(NINE_DEPENDENCIES[index].name(), ValidationValue::Typed(&numbers[index]))
    });

    let duplicate = [
        valid.as_slice(),
        &[NamedValidationDependency::new(
            "d8",
            ValidationValue::Typed(&numbers[8]),
        )],
    ]
    .concat();
    let error = bound
        .validate_named(ValidationValue::Text("target"), &duplicate)
        .expect_err("duplicate heap-buffer binding is rejected before execution");
    assert_named_binding_error(&error, ExecutionErrorKind::DuplicateDependencyBinding, "d8");

    let unknown = [
        valid.as_slice(),
        &[NamedValidationDependency::new(
            "unknown",
            ValidationValue::Typed(&numbers[0]),
        )],
    ]
    .concat();
    let error = bound
        .validate_named(ValidationValue::Text("target"), &unknown)
        .expect_err("unknown heap-buffer binding is rejected before execution");
    assert_named_binding_error(&error, ExecutionErrorKind::UnknownDependencyBinding, "unknown");

    let error = bound
        .validate_named(ValidationValue::Text("target"), &valid[..8])
        .expect_err("missing final heap-buffer slot is reported before execution");
    assert_named_binding_error(&error, ExecutionErrorKind::MissingDependencyBinding, "d8");
}

#[test]
fn test_bind_takes_dependency_specs_from_selected_signature() {
    let bound = DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    assert_eq!(bound.dependency_specs(), DEPENDENCIES);
}

#[test]
fn test_validate_reports_missing_dependency_name_rule_and_path() {
    let bound = MUST_NOT_EXECUTE_DESCRIPTOR
        .bind(RULE_ID, 0, &[])
        .expect("dependency slots in signature order must bind");
    let maximum = 10_u64;
    let values = [ValidationValue::Missing, ValidationValue::Typed(&maximum)];
    let minimum_path = ValidationPath::root().with_field("range").with_field("minimum");
    let maximum_path = ValidationPath::root().with_field("range").with_field("maximum");
    let paths = [minimum_path.clone(), maximum_path.clone()];
    let context = BoundValidationContext::new_with_paths(&values, &paths)
        .expect("dependency values and paths have matching lengths");

    let error = bound
        .validate(ValidationValue::Text("value"), &context)
        .expect_err("a required missing dependency must fail before adapter execution");

    assert_eq!(error.kind(), ExecutionErrorKind::MissingRequiredDependencyValue);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("minimum"));
    assert_eq!(error.path(), &minimum_path);

    let named = [
        NamedValidationDependency::new("maximum", ValidationValue::Typed(&maximum)).with_path(&maximum_path),
        NamedValidationDependency::new("minimum", ValidationValue::Missing).with_path(&minimum_path),
    ];
    let error = bound
        .validate_named(ValidationValue::Text("value"), &named)
        .expect_err("a required missing dependency must fail before adapter execution");
    assert_eq!(error.kind(), ExecutionErrorKind::MissingRequiredDependencyValue);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("minimum"));
    assert_eq!(error.path(), &minimum_path);
}

#[test]
fn test_validate_reports_wrong_dependency_type_name_rule_and_path() {
    let bound = MUST_NOT_EXECUTE_DESCRIPTOR
        .bind(RULE_ID, 0, &[])
        .expect("dependency slots in signature order must bind");
    let minimum = 1_u64;
    let values = [ValidationValue::Typed(&minimum), ValidationValue::Text("ten")];
    let minimum_path = ValidationPath::root().with_field("range").with_field("minimum");
    let maximum_path = ValidationPath::root().with_field("range").with_field("maximum");
    let paths = [minimum_path, maximum_path.clone()];
    let context = BoundValidationContext::new_with_paths(&values, &paths)
        .expect("dependency values and paths have matching lengths");

    let error = bound
        .validate(ValidationValue::Text("value"), &context)
        .expect_err("a dependency with the wrong type must fail before adapter execution");

    assert_eq!(error.kind(), ExecutionErrorKind::DependencyTypeMismatch);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("maximum"));
    assert_eq!(error.path(), &maximum_path);

    let named = [
        NamedValidationDependency::new("maximum", ValidationValue::Text("ten")).with_path(&maximum_path),
        NamedValidationDependency::new("minimum", ValidationValue::Typed(&minimum)),
    ];
    let error = bound
        .validate_named(ValidationValue::Text("value"), &named)
        .expect_err("a dependency with the wrong type must fail before adapter execution");
    assert_eq!(error.kind(), ExecutionErrorKind::DependencyTypeMismatch);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("maximum"));
    assert_eq!(error.path(), &maximum_path);
}

#[test]
fn test_context_rejects_mismatched_value_and_path_counts_at_root() {
    let minimum = 1_u64;
    let values = [ValidationValue::Typed(&minimum)];

    let error =
        BoundValidationContext::new_with_paths(&values, &[]).expect_err("dependency value and path counts must match");

    assert_eq!(error.kind(), ExecutionErrorKind::AdapterContractViolation);
    assert_eq!(error.dependency(), None);
    assert_eq!(error.path(), &ValidationPath::root());
}

#[test]
fn test_validate_named_reorders_same_type_dependencies_and_paths() {
    let bound = TEXT_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let first_path = ValidationPath::root().with_field("first_value");
    let second_path = ValidationPath::root().with_field("second_value");
    let dependencies = [
        NamedValidationDependency::new("second", ValidationValue::Text("second value")).with_path(&second_path),
        NamedValidationDependency::new("first", ValidationValue::Text("first value")).with_path(&first_path),
    ];

    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &dependencies)
            .expect("named dependencies are reordered by signature"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_defaults_missing_dependency_path_to_root_after_reordering() {
    let bound = ROOT_FIRST_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let second_path = ValidationPath::root().with_field("second_value");
    let dependencies = [
        NamedValidationDependency::new("second", ValidationValue::Text("second value")).with_path(&second_path),
        NamedValidationDependency::new("first", ValidationValue::Text("first value")),
    ];

    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &dependencies)
            .expect("named dependencies are reordered and missing paths default to root"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_reorders_nine_dependencies_without_paths() {
    let bound = NINE_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let numbers: [u64; 9] = std::array::from_fn(|index| index as u64);
    let dependencies: [NamedValidationDependency<'_>; 9] = std::array::from_fn(|index| {
        let slot = 8 - index;
        NamedValidationDependency::new(NINE_DEPENDENCIES[slot].name(), ValidationValue::Typed(&numbers[slot]))
    });

    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &dependencies)
            .expect("nine named dependencies are reordered by signature"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_nine_dependencies_reorders_mixed_paths() {
    let bound = NINE_PATH_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let numbers: [u64; 9] = std::array::from_fn(|index| index as u64);
    let path_zero = nine_path_zero();
    let path_eight = nine_path_eight();
    let dependencies: [NamedValidationDependency<'_>; 9] = std::array::from_fn(|index| {
        let slot = 8 - index;
        let dependency =
            NamedValidationDependency::new(NINE_DEPENDENCIES[slot].name(), ValidationValue::Typed(&numbers[slot]));
        match slot {
            0 => dependency.with_path(&path_zero),
            8 => dependency.with_path(&path_eight),
            _ => dependency,
        }
    });

    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &dependencies)
            .expect("nine named dependencies are reordered with mixed paths"),
        ValidationOutcome::Valid,
    );
}

#[test]
fn test_validate_named_nine_dependencies_preserves_type_error_path() {
    let bound = NINE_PATH_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let numbers: [u64; 9] = std::array::from_fn(|index| index as u64);
    let error_path = nine_path_eight();
    let dependencies: [NamedValidationDependency<'_>; 9] = std::array::from_fn(|index| {
        let slot = 8 - index;
        if slot == 8 {
            NamedValidationDependency::new("d8", ValidationValue::Text("wrong")).with_path(&error_path)
        } else {
            NamedValidationDependency::new(NINE_DEPENDENCIES[slot].name(), ValidationValue::Typed(&numbers[slot]))
        }
    });

    let error = bound
        .validate_named(ValidationValue::Text("target"), &dependencies)
        .expect_err("the type mismatch keeps the supplied slot path");
    assert_eq!(error.kind(), ExecutionErrorKind::DependencyTypeMismatch);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("d8"));
    assert_eq!(error.path(), &error_path);
}

#[test]
fn test_validate_named_duplicate_takes_priority_over_missing_slot() {
    let bound = TEXT_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let first = NamedValidationDependency::new("first", ValidationValue::Text("first value"));

    let error = bound
        .validate_named(ValidationValue::Text("target"), &[first, first])
        .expect_err("duplicate input is reported before a missing signature slot");
    assert_eq!(error.kind(), ExecutionErrorKind::DuplicateDependencyBinding);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("first"));
    assert_eq!(error.path(), &ValidationPath::root());
    assert!(!format!("{error:?}").contains("first value"));
}

#[test]
fn test_validate_named_rejects_duplicate_unknown_and_missing_names() {
    let bound = TEXT_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let first = NamedValidationDependency::new("first", ValidationValue::Text("first value"));
    let second = NamedValidationDependency::new("second", ValidationValue::Text("second value"));

    let duplicate = [first, first];
    let error = bound
        .validate_named(ValidationValue::Text("target"), &duplicate)
        .expect_err("duplicate names are rejected");
    assert_eq!(error.kind(), ExecutionErrorKind::DuplicateDependencyBinding);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("first"));

    let unknown = [
        first,
        second,
        NamedValidationDependency::new("other", ValidationValue::Text("hidden")),
    ];
    let error = bound
        .validate_named(ValidationValue::Text("target"), &unknown)
        .expect_err("unknown names are rejected");
    assert_eq!(error.kind(), ExecutionErrorKind::UnknownDependencyBinding);
    assert_eq!(error.dependency(), Some("other"));
    assert!(!format!("{error:?}").contains("hidden"));

    let missing = [first];
    let error = bound
        .validate_named(ValidationValue::Text("target"), &missing)
        .expect_err("every declared slot must be supplied");
    assert_eq!(error.kind(), ExecutionErrorKind::MissingDependencyBinding);
    assert_eq!(error.dependency(), Some("second"));
}

#[test]
fn test_validate_named_reports_dependency_shape_with_rule_and_path() {
    let bound = TEXT_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let wrong = 7_u64;
    let first_path = ValidationPath::root().with_field("first_value");
    let dependencies = [
        NamedValidationDependency::new("first", ValidationValue::Typed(&wrong)).with_path(&first_path),
        NamedValidationDependency::new("second", ValidationValue::Text("second value")),
    ];

    let error = bound
        .validate_named(ValidationValue::Text("target"), &dependencies)
        .expect_err("a dependency with the wrong type is rejected");
    assert_eq!(error.kind(), ExecutionErrorKind::DependencyTypeMismatch);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("first"));
    assert_eq!(error.path(), &first_path);
}

#[test]
fn test_validate_named_zero_dependencies_matches_ordered_validation() {
    let bound = BoundValidator::try_from_prepared::<String>(RULE_ID, Arc::new(NoDependencyAdapter))
        .expect("zero-dependency prepared rule binds");
    let named = bound
        .validate_named(ValidationValue::Typed(&String::from("target")), &[])
        .expect("empty named dependencies are valid");
    let ordered = bound
        .validate(
            ValidationValue::Typed(&String::from("target")),
            &BoundValidationContext::new(&[]),
        )
        .expect("empty ordered context is valid");
    assert_eq!(named, ordered);
}

struct MustNotExecuteZeroDependencyAdapter;

impl PreparedValidator for MustNotExecuteZeroDependencyAdapter {
    fn input_type(&self) -> InputType {
        InputType::of::<String>()
    }
    fn dependency_specs(&self) -> &'static [DependencySpec] {
        &[]
    }
    fn validate(
        &self,
        _: ValidationValue<'_>,
        _: &BoundValidationContext<'_>,
    ) -> Result<PreparedOutcome, ExecutionError> {
        panic!("unknown named bindings must be rejected before adapter execution")
    }
}

#[test]
fn test_validate_named_zero_dependency_rejects_unknown_binding_before_execution() {
    let bound = BoundValidator::try_from_prepared::<String>(RULE_ID, Arc::new(MustNotExecuteZeroDependencyAdapter))
        .expect("zero-dependency adapter binds");
    let dependencies = [NamedValidationDependency::new(
        "unknown",
        ValidationValue::Text("value"),
    )];
    let error = bound
        .validate_named(ValidationValue::Typed(&String::from("target")), &dependencies)
        .expect_err("unknown named dependency is rejected");
    assert_eq!(error.kind(), ExecutionErrorKind::UnknownDependencyBinding);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("unknown"));
    assert_eq!(error.path(), &ValidationPath::root());
}

#[test]
fn test_bound_validator_preserves_adapter_error_path_without_adding_target_prefix() {
    let bound = BoundValidator::try_from_prepared::<String>(RULE_ID, Arc::new(PathErrorAdapter))
        .expect("zero-dependency prepared rule binds");

    let error = bound
        .validate(
            ValidationValue::Typed(&String::from("target")),
            &BoundValidationContext::new(&[]),
        )
        .expect_err("the adapter returns an execution error");

    assert_eq!(error.kind(), ExecutionErrorKind::ExternalFailure);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.path().render(), "nested");
    assert_eq!(error.dependency(), None);
}

#[test]
fn test_bound_validator_preserves_declared_dependency_error_path() {
    static SIGNATURES: &[ValidatorSignature] = &[ValidatorSignature::new(
        InputType::Text,
        SINGLE_DEPENDENCIES,
        prepare_dependency_error_adapter,
    )];
    let descriptor = ValidatorDescriptor::new(SIGNATURES);
    let bound = descriptor.bind(RULE_ID, 0, &[]).expect("dependency rule binds");
    let value = "dependency";
    let path = ValidationPath::root().with_field("profile").with_field("email");
    let values = [ValidationValue::Text(value)];
    let paths = [path.clone()];
    let context =
        BoundValidationContext::new_with_paths(&values, &paths).expect("dependency value and path counts match");

    let error = bound
        .validate(ValidationValue::Text("target"), &context)
        .expect_err("the adapter reports an error at its dependency");

    assert_eq!(error.kind(), ExecutionErrorKind::ExternalFailure);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("item"));
    assert_eq!(error.path(), &path);
}

#[test]
fn test_validate_named_one_dependency_preserves_paths_and_shape_errors() {
    let bound = SINGLE_DESCRIPTOR.bind(RULE_ID, 0, &[]).expect("signature binds");
    let path = ValidationPath::root().with_field("item");
    let dependency = NamedValidationDependency::new("item", ValidationValue::Text("dependency value"));
    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &[dependency])
            .expect("one named dependency binds"),
        ValidationOutcome::Valid,
    );

    let dependency = NamedValidationDependency::new("item", ValidationValue::Text("dependency value")).with_path(&path);
    assert_eq!(
        bound
            .validate_named(ValidationValue::Text("target"), &[dependency])
            .expect("one named dependency with a path binds"),
        ValidationOutcome::Valid,
    );

    let wrong = NamedValidationDependency::new("item", ValidationValue::Typed(&7_u64)).with_path(&path);
    let error = bound
        .validate_named(ValidationValue::Text("target"), &[wrong])
        .expect_err("dependency type mismatch is preserved");
    assert_eq!(error.kind(), ExecutionErrorKind::DependencyTypeMismatch);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("item"));
    assert_eq!(error.path(), &path);

    let error = bound
        .validate_named(ValidationValue::Text("target"), &[])
        .expect_err("missing dependency is preserved");
    assert_eq!(error.kind(), ExecutionErrorKind::MissingDependencyBinding);
    assert_eq!(error.rule_id(), Some(RULE_ID));
    assert_eq!(error.dependency(), Some("item"));
}
