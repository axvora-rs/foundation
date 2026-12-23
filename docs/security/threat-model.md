# Foundation threat model

**Component:** `foundation` (`axvora-core`)
**Parent model:** [../../../THREAT_MODEL.md](../../../THREAT_MODEL.md)

## Assets

- Shared domain contracts: `ServiceId`, request `Context`, typed identifiers.
- Data-loss-prevention (DLP) decisions over untrusted text.
- Metadata carried between services (resource names, values).

## Trust boundaries

- Any text or metadata handed to `axvora-core` is untrusted until validated. This
  crate sits below every other component and holds no I/O authority of its own.
- DLP is an inspection boundary, not an enforcement boundary: a caller that
  ignores its decision gains nothing from the crate.

## Threats and controls

| STRIDE | Threat | Implemented control | Evidence |
|---|---|---|---|
| Spoofing | Forged service identity in deserialized metadata | `ServiceId` deserialization validates its shape | `service_id_deserialization_validates` |
| Tampering | Sensitive context leaking through `Debug` | `Context` debug redacts resource names and values | `context_debug_redacts_resource_names_and_values` |
| Information disclosure | Secrets/PII in free text | DLP detects and redacts private-key blocks | `private_key_blocks_are_detected_and_redacted` |
| Information disclosure | Policy silently ignored | Policy selects report/redact/block explicitly | `policy_decides_report_redact_and_block` |
| Information disclosure | Truncated input reported as clean | Truncation blocks redaction instead of claiming success | `truncation_blocks_redaction_instead_of_claiming_success` |
| Denial of service | Oversized input or hostile policy | Input and policy bounds enforced | `input_and_policy_bounds_are_enforced` |

## Residual risks / gaps

- DLP is pattern/heuristic detection. It reduces leakage; it does not guarantee
  that every secret class is caught, and it does not inspect data that never
  passes through it.
- Callers must actually apply the returned decision; the crate cannot enforce it.
- No network, storage or authentication surface lives here, so those threats are
  owned by the consuming repositories.

**Reviewed:** 2026-12-22
