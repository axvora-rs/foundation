//! Bounded, dependency-free data-loss prevention scanning.
//!
//! Detectors return byte ranges and data classes only: matched values are
//! never stored in findings or rendered in errors. Callers decide whether to
//! report, redact, or block based on an explicit [`DlpPolicy`].

use std::{collections::BTreeSet, fmt};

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
    fn new(class: DataClass, start: usize, end: usize) -> Self {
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

    fn overlaps(self, other: Self) -> bool {
        self.start() < other.end() && other.start() < self.end()
    }
}

/// What to do when a protected class is found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlpAction {
    Report,
    Redact,
    Block,
}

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
        let mut findings = detect(input);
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

/// Final action for one inspection under one policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlpDecision {
    Allow,
    Redact,
    Block,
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

fn detect(input: &str) -> Vec<Finding> {
    let bytes = input.as_bytes();
    let mut findings = Vec::new();
    detect_private_keys(input, &mut findings);
    detect_tokens(bytes, &mut findings);
    detect_emails(bytes, &mut findings);
    detect_credit_cards(bytes, &mut findings);
    detect_ibans(bytes, &mut findings);
    findings
}

fn detect_private_keys(input: &str, findings: &mut Vec<Finding>) {
    let mut offset = 0;
    while let Some(relative) = input[offset..].find("-----BEGIN") {
        let start = offset + relative;
        let header_end = input[start..].find("-----").and_then(|first| {
            let after = start + first + 5;
            input[after..]
                .find("-----")
                .map(|second| after + second + 5)
        });
        let header_limit = header_end.unwrap_or((start + 128).min(input.len()));
        if input[start..header_limit].contains("PRIVATE KEY") {
            let end = input[start..]
                .find("-----END")
                .and_then(|relative_end| {
                    let end_start = start + relative_end;
                    input[end_start..]
                        .find("-----")
                        .map(|second| end_start + second + 5)
                })
                .unwrap_or(input.len());
            findings.push(Finding::new(DataClass::PrivateKey, start, end));
            offset = end;
        } else {
            offset = start + 5;
        }
    }
}

fn detect_tokens(bytes: &[u8], findings: &mut Vec<Finding>) {
    const PREFIXES: [&[u8]; 6] = [b"sk-", b"ghp_", b"github_pat_", b"xoxb-", b"AKIA", b"ASIA"];
    let mut index = 0;
    while index < bytes.len() {
        if !token_byte(bytes[index]) {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && token_byte(bytes[index]) {
            index += 1;
        }
        let token = &bytes[start..index];
        if token.len() >= 24
            && PREFIXES
                .iter()
                .any(|prefix| token.starts_with(prefix) && token.len() >= prefix.len() + 16)
        {
            findings.push(Finding::new(DataClass::ApiKey, start, index));
        }
    }
}

fn token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
}

fn detect_emails(bytes: &[u8], findings: &mut Vec<Finding>) {
    for at in 0..bytes.len() {
        if bytes[at] != b'@' {
            continue;
        }
        let mut start = at;
        while start > 0 && email_local(bytes[start - 1]) {
            start -= 1;
        }
        let mut end = at + 1;
        while end < bytes.len() && email_domain(bytes[end]) {
            end += 1;
        }
        let domain = &bytes[at + 1..end];
        if start < at
            && domain.contains(&b'.')
            && domain
                .rsplit(|byte| *byte == b'.')
                .next()
                .is_some_and(|tld| tld.len() >= 2 && tld.iter().all(u8::is_ascii_alphabetic))
        {
            findings.push(Finding::new(DataClass::Email, start, end));
        }
    }
}

fn email_local(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"._%+-".contains(&byte)
}

fn email_domain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')
}

fn detect_credit_cards(bytes: &[u8], findings: &mut Vec<Finding>) {
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        let start = index;
        let mut digits = Vec::new();
        let mut end = index;
        while end < bytes.len()
            && (bytes[end].is_ascii_digit() || matches!(bytes[end], b' ' | b'-'))
        {
            if bytes[end].is_ascii_digit() {
                digits.push(bytes[end] - b'0');
            }
            end += 1;
        }
        while end > start && matches!(bytes[end - 1], b' ' | b'-') {
            end -= 1;
        }
        if (13..=19).contains(&digits.len()) && luhn(&digits) {
            findings.push(Finding::new(DataClass::CreditCard, start, end));
        }
        index = end.max(index + 1);
    }
}

fn luhn(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    for (index, digit) in digits.iter().rev().enumerate() {
        let mut value = u32::from(*digit);
        if index % 2 == 1 {
            value *= 2;
            if value > 9 {
                value -= 9;
            }
        }
        sum += value;
    }
    sum.is_multiple_of(10)
}

fn detect_ibans(bytes: &[u8], findings: &mut Vec<Finding>) {
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_alphanumeric() {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_alphanumeric() {
            index += 1;
        }
        let candidate = &bytes[start..index];
        if (15..=34).contains(&candidate.len())
            && candidate[0].is_ascii_uppercase()
            && candidate[1].is_ascii_uppercase()
            && candidate[2].is_ascii_digit()
            && candidate[3].is_ascii_digit()
            && iban_mod97(candidate) == 1
        {
            findings.push(Finding::new(DataClass::Iban, start, index));
        }
    }
}

fn iban_mod97(candidate: &[u8]) -> u32 {
    let rearranged = candidate[4..].iter().chain(candidate[..4].iter());
    let mut remainder = 0u32;
    for byte in rearranged {
        let value = if byte.is_ascii_digit() {
            u32::from(byte - b'0')
        } else {
            u32::from(byte.to_ascii_uppercase() - b'A') + 10
        };
        remainder = (remainder * if value >= 10 { 100 } else { 10 } + value) % 97;
    }
    remainder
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

impl fmt::Display for DlpDecision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Allow => "allow",
            Self::Redact => "redact",
            Self::Block => "block",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(action: DlpAction, classes: &[DataClass]) -> DlpPolicy {
        DlpPolicy::new(action, classes.iter().copied(), 16, 4096)
            .unwrap_or_else(|error| panic!("valid policy: {error}"))
    }

    #[test]
    fn detects_each_supported_class_without_retaining_values() {
        let credit_card = "4111 1111 1111 1111";
        let iban = "GB82WEST12345698765432";
        let input = format!(
            "mail alice@example.test card {credit_card} iban {iban} key sk-abcdefghijklmnopqrstuvwx"
        );
        let inspection = policy(DlpAction::Report, &[])
            .inspect(&input)
            .unwrap_or_else(|error| panic!("{error}"));
        let classes = inspection
            .findings()
            .iter()
            .map(|finding| finding.class())
            .collect::<Vec<_>>();
        for expected in [
            DataClass::Email,
            DataClass::CreditCard,
            DataClass::Iban,
            DataClass::ApiKey,
        ] {
            assert!(classes.contains(&expected), "{expected:?} in {classes:?}");
        }
        let rendered = format!("{inspection:?}");
        assert!(!rendered.contains("alice@example.test"));
        assert!(!rendered.contains(credit_card));
    }

    #[test]
    fn rejects_invalid_checksums_and_keeps_valid_ones() {
        let policy = policy(DlpAction::Report, &[]);
        assert!(
            policy
                .inspect("4111 1111 1111 1112")
                .unwrap_or_else(|error| panic!("{error}"))
                .is_clean()
        );
        assert!(
            !policy
                .inspect("4111 1111 1111 1111")
                .unwrap_or_else(|error| panic!("{error}"))
                .is_clean()
        );
        assert!(
            policy
                .inspect("GB82WEST12345698765431")
                .unwrap_or_else(|error| panic!("{error}"))
                .is_clean()
        );
    }

    #[test]
    fn private_key_blocks_are_detected_and_redacted() {
        let input = "before -----BEGIN PRIVATE KEY-----\nMIIE\n-----END PRIVATE KEY----- after";
        let policy = policy(DlpAction::Redact, &[DataClass::PrivateKey]);
        let inspection = policy
            .inspect(input)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(inspection.decision(&policy), DlpDecision::Redact);
        let redacted = inspection
            .redact(&policy, input)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(redacted.contains("[REDACTED:private-key]"));
        assert!(!redacted.contains("MIIE"));
    }

    #[test]
    fn policy_decides_report_redact_and_block() {
        let input = "contact alice@example.test";
        let email = [DataClass::Email];
        for (action, expected) in [
            (DlpAction::Report, DlpDecision::Allow),
            (DlpAction::Redact, DlpDecision::Redact),
            (DlpAction::Block, DlpDecision::Block),
        ] {
            let policy = policy(action, &email);
            let inspection = policy
                .inspect(input)
                .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(inspection.decision(&policy), expected);
        }
        let unrelated = policy(DlpAction::Block, &[DataClass::Iban]);
        let inspection = unrelated
            .inspect(input)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(inspection.decision(&unrelated), DlpDecision::Allow);
    }

    #[test]
    fn truncation_blocks_redaction_instead_of_claiming_success() {
        let policy = DlpPolicy::new(DlpAction::Redact, [DataClass::Email], 1, 4096)
            .unwrap_or_else(|error| panic!("{error}"));
        let input = "a@example.test b@example.test";
        let inspection = policy
            .inspect(input)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(inspection.truncated());
        assert_eq!(inspection.decision(&policy), DlpDecision::Block);
        assert!(inspection.redact(&policy, input).is_err());
    }

    #[test]
    fn protected_match_after_the_limit_still_blocks() {
        // The protected email is dropped by the finding limit; relevance must
        // be computed over every finding, not just the kept ones.
        let policy = DlpPolicy::new(DlpAction::Redact, [DataClass::Email], 1, 4096)
            .unwrap_or_else(|error| panic!("{error}"));
        let input = "4111 1111 1111 1111 alice@example.test";
        let inspection = policy
            .inspect(input)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(inspection.truncated());
        assert_eq!(
            inspection.findings()[0].class(),
            DataClass::CreditCard,
            "the email must be the dropped finding"
        );
        assert_eq!(inspection.decision(&policy), DlpDecision::Block);
        assert!(inspection.redact(&policy, input).is_err());
    }

    #[test]
    fn input_and_policy_bounds_are_enforced() {
        assert_eq!(
            DlpPolicy::new(DlpAction::Block, [], 0, 10).err(),
            Some(DlpError::InvalidPolicy)
        );
        let policy =
            DlpPolicy::new(DlpAction::Block, [], 2, 4).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(policy.inspect("12345").err(), Some(DlpError::InputTooLarge));
    }
}
