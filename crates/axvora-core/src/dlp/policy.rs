//! DLP policy construction, inspection, and redaction decisions.

use std::collections::BTreeSet;

use super::detect_input;
use super::{DataClass, DlpAction, DlpDecision, DlpError, Finding};

/// Enforcement policy for scanned payloads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DlpPolicy {
    action: DlpAction,
    protected: BTreeSet<DataClass>,
    max_findings: usize,
    max_input_bytes: usize,
}

impl Default for DlpPolicy {
    fn default() -> Self {
        Self {
            action: DlpAction::Report,
            protected: BTreeSet::new(),
            max_findings: 64,
            max_input_bytes: 1024 * 1024,
        }
    }
}

impl DlpPolicy {
    const MAX_FINDINGS: usize = 1024;
    const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

    pub fn new(
        action: DlpAction,
        protected: impl IntoIterator<Item = DataClass>,
        max_findings: usize,
        max_input_bytes: usize,
    ) -> Result<Self, DlpError> {
        if max_findings == 0
            || max_findings > Self::MAX_FINDINGS
            || max_input_bytes == 0
            || max_input_bytes > Self::MAX_INPUT_BYTES
        {
            return Err(DlpError::InvalidPolicy);
        }
        Ok(Self {
            action,
            protected: protected.into_iter().collect(),
            max_findings,
            max_input_bytes,
        })
    }

    /// Blocks every supported class with the default bounds.
    pub fn strict() -> Self {
        Self {
            action: DlpAction::Block,
            protected: all_classes(),
            ..Self::default()
        }
    }

    pub fn action(&self) -> DlpAction {
        self.action
    }

    pub fn protected(&self) -> &BTreeSet<DataClass> {
        &self.protected
    }

    /// Scans `input` and reports non-overlapping findings in source order.
    pub fn inspect(&self, input: &str) -> Result<DlpInspection, DlpError> {
        if input.len() > self.max_input_bytes {
            return Err(DlpError::InputTooLarge);
        }
        let mut findings = detect_input(input);
        findings.sort_unstable_by_key(|finding| (finding.start(), finding.end()));
        let mut non_overlapping: Vec<Finding> = Vec::new();
        for finding in findings {
            if non_overlapping
                .last()
                .is_none_or(|previous| !previous.overlaps(finding))
            {
                non_overlapping.push(finding);
            }
        }
        let truncated = non_overlapping.len() > self.max_findings;
        // Keep the classes of the dropped findings so a protected match after
        // the limit still counts as relevant.
        let overflow = if truncated {
            non_overlapping[self.max_findings..]
                .iter()
                .map(|finding| finding.class())
                .collect()
        } else {
            BTreeSet::new()
        };
        non_overlapping.truncate(self.max_findings);
        Ok(DlpInspection {
            findings: non_overlapping,
            truncated,
            overflow,
        })
    }
}

/// Result of one bounded scan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DlpInspection {
    findings: Vec<Finding>,
    truncated: bool,
    /// Classes present only in findings dropped by the limit.
    overflow: BTreeSet<DataClass>,
}

impl DlpInspection {
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }

    /// True when the finding limit was reached and more matches may remain.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /// Applies the policy to this inspection. A truncated scan never claims a
    /// successful redaction or allow decision under a non-reporting policy.
    pub fn decision(&self, policy: &DlpPolicy) -> DlpDecision {
        let relevant = self
            .findings
            .iter()
            .any(|finding| policy.protected.contains(&finding.class()))
            || self
                .overflow
                .iter()
                .any(|class| policy.protected.contains(class));
        if !relevant {
            return DlpDecision::Allow;
        }
        if self.truncated && policy.action != DlpAction::Report {
            return DlpDecision::Block;
        }
        match policy.action {
            DlpAction::Report => DlpDecision::Allow,
            DlpAction::Redact => DlpDecision::Redact,
            DlpAction::Block => DlpDecision::Block,
        }
    }

    /// Replaces protected findings with class-labelled placeholders. Only call
    /// this when [`Self::decision`] returned [`DlpDecision::Redact`].
    pub fn redact(&self, policy: &DlpPolicy, input: &str) -> Result<String, DlpError> {
        if self.decision(policy) != DlpDecision::Redact {
            return Err(DlpError::NotRedactable);
        }
        let mut output = input.to_owned();
        for finding in self.findings.iter().rev() {
            if policy.protected.contains(&finding.class()) {
                output.replace_range(
                    finding.start()..finding.end(),
                    &format!("[REDACTED:{}]", finding.class().as_str()),
                );
            }
        }
        Ok(output)
    }
}

fn all_classes() -> BTreeSet<DataClass> {
    [
        DataClass::Email,
        DataClass::CreditCard,
        DataClass::Iban,
        DataClass::ApiKey,
        DataClass::PrivateKey,
    ]
    .into_iter()
    .collect()
}
