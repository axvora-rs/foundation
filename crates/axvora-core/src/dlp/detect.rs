//! Detectors for supported sensitive-data classes.

use super::{DataClass, Finding};

pub(super) fn detect(input: &str) -> Vec<Finding> {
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
