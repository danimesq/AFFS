# 🌈 Licensing and Source Provenance

## 🌈 Current repository state
No AFFS repository license has been selected. Do not assume MIT, Apache-2.0, GPL, BSD or another license. Choosing the license is a human governance decision. Do not add/change LICENSE without explicit approval.

## 🌈 Reading is not reuse permission
Agents may read upstream source, tests and docs. This does not authorize copying, line-by-line translation or importing implementation fragments. Default status is **reference-only**. Prefer independent implementation from public specifications, documented behavior and independently written notes.

## 🌈 File-level review
Do not infer an entire repository's licensing from one top-level file. Check per-file SPDX headers, copyright, dual licensing, imported/generated files, exceptions, firmware blobs, test fixtures and documentation terms.

## 🌈 Provenance manifest
~~~yaml
project:
repository:
commit:
path:
retrieved_at:
copyright:
spdx_identifier:
license_files:
exceptions:
source_role: reference-only
review_status: pending
notes:
~~~

Possible source roles: reference-only, behavioral-specification, compatibility-test-reference, independent-reimplementation-input and approved-import. Approved import requires explicit human review.

## 🌈 Standards and dependencies
Specifications may have copyright/access terms separate from implementation licenses. Record standard identifiers and section citations; do not copy protected standards text without permission.

For every Rust dependency record version/source, license metadata, transitive report, feature flags, maintenance/security status and lockfile entry.

AI authorship does not make generated code automatically free of third-party rights. Keep provenance, dependency checks and human review.
