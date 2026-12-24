//! Bounded, dependency-free data-loss prevention scanning.
//!
//! Detectors return byte ranges and data classes only: matched values are
//! never stored in findings or rendered in errors. Callers decide whether to
//! report, redact, or block based on an explicit [`DlpPolicy`].

mod detect;
mod policy;
mod types;

pub use policy::{DlpInspection, DlpPolicy};
pub use types::{DataClass, DlpAction, DlpDecision, DlpError, Finding};

/// Detects raw findings for policy inspection. Sibling modules reach the
/// detector through this parent-level contract instead of importing the
/// private `detect` module.
pub(crate) fn detect_input(input: &str) -> Vec<Finding> {
    detect::detect(input)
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
