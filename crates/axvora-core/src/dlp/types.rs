//! DLP domain types: classes, findings, actions, decisions, and errors.

use std::fmt;

/// Category of sensitive data found in a payload.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DataClass {
    Email,
    CreditCard,
    Iban,
    ApiKey,
    PrivateKey,
}

impl DataClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::CreditCard => "credit-card",
            Self::Iban => "iban",
            Self::ApiKey => "api-key",
            Self::PrivateKey => "private-key",
        }
    }
}

/// One detected range. The range indexes the scanned input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Finding {
    class: DataClass,
    range: (usize, usize),
}

impl Finding {
    pub(crate) fn new(class: DataClass, start: usize, end: usize) -> Self {
        Self {
            class,
            range: (start, end),
        }
    }

    pub fn class(self) -> DataClass {
        self.class
    }

    pub fn start(self) -> usize {
        self.range.0
    }

    pub fn end(self) -> usize {
        self.range.1
    }

    pub(crate) fn overlaps(self, other: Self) -> bool {
        self.start() < other.end() && other.start() < self.end()
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} at {}..{}",
            self.class.as_str(),
            self.start(),
            self.end()
        )
    }
}

/// What to do when a protected class is found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlpAction {
    Report,
    Redact,
    Block,
}

/// Final action for one inspection under one policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlpDecision {
    Allow,
    Redact,
    Block,
}

impl fmt::Display for DlpDecision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Allow => "allow",
            Self::Redact => "redact",
            Self::Block => "block",
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlpError {
    InvalidPolicy,
    InputTooLarge,
    NotRedactable,
}

impl fmt::Display for DlpError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidPolicy => "DLP policy bounds are invalid",
            Self::InputTooLarge => "DLP input exceeds the configured bound",
            Self::NotRedactable => "DLP inspection cannot be redacted under this policy",
        })
    }
}

impl std::error::Error for DlpError {}
