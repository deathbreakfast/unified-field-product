//! Typed errors for welcome / product usage queries.

use std::fmt;

/// Failure while querying or aggregating page-view usage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageQueryError {
    /// Host did not provide a Spectra handle (or equivalent).
    SpectraUnavailable,
    /// Spectra router query failed.
    QueryFailed {
        /// Safe error class / message from the backend (no PII).
        cause: String,
    },
}

impl fmt::Display for UsageQueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpectraUnavailable => {
                write!(f, "spectra unavailable for usage query")
            }
            Self::QueryFailed { cause } => {
                write!(f, "usage query failed: {cause}")
            }
        }
    }
}

impl std::error::Error for UsageQueryError {}

/// Failure while deleting one viewer's page-view rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageDeleteError {
    /// Host did not provide a Spectra handle.
    SpectraUnavailable,
    /// Spectra rejected or failed a delete call.
    DeleteFailed {
        /// Backend error text (no viewer key).
        cause: String,
    },
    /// The backend kept reporting more rows after the loop cap.
    TooManyBatches,
}

impl fmt::Display for UsageDeleteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpectraUnavailable => write!(f, "spectra unavailable for page-view delete"),
            Self::DeleteFailed { cause } => write!(f, "page-view delete failed: {cause}"),
            Self::TooManyBatches => write!(f, "page-view delete did not finish"),
        }
    }
}

impl std::error::Error for UsageDeleteError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_omits_viewer_key_and_paths() {
        let err = UsageQueryError::QueryFailed {
            cause: "backend timeout".into(),
        };
        let s = err.to_string();
        assert!(s.contains("usage query failed"));
        assert!(s.contains("backend timeout"));
        assert!(!s.contains("viewer_key"));
        assert!(!s.contains('@'));
    }
}
