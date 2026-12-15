// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Opaque identities for failures retained by one validation report.

use qubit_atomic::atomic::primitive::AtomicU64;

/// Identifies one retained failure within its originating report.
///
/// IDs are issued by [`super::ValidationReport::record_outcome`]. A caller
/// cannot construct an ID, and a report rejects IDs issued by another report.
///
/// # Examples
///
/// ```
/// use qubit_validator::FailureId;
/// use qubit_validator::ValidationOutcome;
/// use qubit_validator::ValidationPath;
/// use qubit_validator::ValidationReport;
/// use qubit_validator::ValidatorId;
/// use qubit_validator::Violation;
/// use qubit_validator::ViolationCode;
///
/// let mut report = ValidationReport::new();
/// let outcome = report.record_outcome(
///     0,
///     ValidationPath::root(),
///     ValidationOutcome::invalid(vec![Violation::new(
///         ValidatorId::new("text.required"),
///         ViolationCode::new("text.blank"),
///     )])?,
/// )?;
/// let failure: FailureId = outcome.failure_ids()[0];
/// assert!(report.failure(failure).is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FailureId {
    /// Process-local identity of the report that issued this failure ID.
    pub(crate) report: u64,
    /// Zero-based position of the retained violation in that report.
    pub(crate) index: usize,
}

impl FailureId {
    /// Creates an ID for a retained failure at `index` in `report`.
    ///
    /// The caller must ensure that the report identity and index refer to an
    /// entry already retained by the originating report.
    ///
    /// # Parameters
    ///
    /// - `report`: process-local identity of the report that retained the
    ///   failure.
    /// - `index`: zero-based position of the failure in that report.
    #[must_use]
    #[inline]
    pub(crate) const fn new(report: u64, index: usize) -> Self {
        Self { report, index }
    }
}

/// Allocates a unique process-local identity for a new report.
///
/// # Panics
///
/// Panics when assigning the next identity would overflow `u64`, after
/// `u64::MAX - 1` report identities have been issued.
#[must_use]
pub(crate) fn next_report_id() -> u64 {
    static NEXT_REPORT_ID: AtomicU64 = AtomicU64::const_new(1);
    NEXT_REPORT_ID
        .relaxed()
        .try_fetch_inc()
        .expect("validation report identity space exhausted")
}

#[cfg(test)]
mod tests {
    use qubit_atomic::atomic::primitive::AtomicU64;

    #[test]
    fn test_report_id_counter_stops_at_u64_max_without_wrapping() {
        let counter = AtomicU64::const_new(u64::MAX - 1);
        assert_eq!(counter.relaxed().try_fetch_inc(), Ok(u64::MAX - 1));
        assert_eq!(counter.relaxed().try_fetch_inc(), Err(u64::MAX));
        assert_eq!(counter.relaxed().try_fetch_inc(), Err(u64::MAX));
        assert_eq!(counter.load_relaxed(), u64::MAX);
    }
}
