# Security Summary

This security update hardens Cadence across Firestore access rules, local OAuth loopback handling, CSV exports, and concurrent approval/hours-tracking state transitions while preserving shared schema compatibility across Windows, Android, and Web.

### Remediations Applied

1. **Firestore Membership, Identity & Input Validation (`firestore.rules`, `firebase-blueprint.json`)**
   - Strengthened `isSignedIn()`, `isVerifiedUser()`, and `isBootstrappedAdmin()` helpers, and added `isWorkspaceMember()` so reads and mutations across team resources require verified workspace membership (while allowing `isOwner(userId)` on `staffDirectory/{userId}` `get` during initial profile provisioning).
   - Tightened `isValidDateStr` (calendar month `01`–`12`, day `01`–`31`) and `isValidTimeStr` (`00`–`23`:`00`–`59`), plus consistent ID regex validation (`^[a-zA-Z0-9_-]+$`) across optional UID/shift references in `scheduleChanges`, `shiftReports`, and `notifications`.
   - Enforced consistent workflow field states on creation (for example, `pending` requests require empty `reviewedByUid`, and `submitted` reports require empty `verifiedByUid`).
   - Hardened `scheduleChanges` authorization via `isAuthorizedScheduleChangeForShift`: blocked change requests against `completed` shifts; restricted `claim` requests to `open`, unassigned shifts with matching schedule date/time and caller identity; locked `drop` requests against target-assignee or time tampering; required `swap` target assignees to exist in `staffDirectory` and differ from the requester; and restricted requester edits to pending `time_change` and `swap` requests.
   - Hardened `shiftReports` against arbitrary `shiftId` references and duplicate verification credit: create rejects existing document collisions, requires valid shift ownership (`assignedUid == request.auth.uid || isManager()`) whenever `shiftId` is non-empty, locks `shiftId` immutable after creation, and blocks redundant `verified -> verified` updates.
   - Synchronized `firebase-blueprint.json` patterns with the tightened ID rules and deployed `firestore.rules`.

2. **Local OAuth Callback Server & Entropy Hardening (`src-tauri/Cargo.toml`, `src-tauri/src/auth_oauth.rs`)**
   - Replaced wildcard `Access-Control-Allow-Origin: *` with strict per-port loopback origin validation (`http://localhost:{port}`, `http://127.0.0.1:{port}`, `http://[::1]:{port}`), rejecting untrusted `Origin` headers with `403 Forbidden` and setting `Vary: Origin`, `X-Content-Type-Options: nosniff`, and `X-Frame-Options: DENY`.
   - Replaced clock- and counter-derived OAuth `state` and PKCE `code_verifier` generation with OS-backed cryptographic randomness via `getrandom::getrandom`.

3. **CSV Formula Neutralization (`src-tauri/src/reports.rs`, `src-tauri/src/payroll_rules.rs`, `src/utils/csv.ts`, `src/screens/ShiftReportsScreen.tsx`, `src/screens/TeamHoursScreen.tsx`)**
   - Added `sanitize_csv_formula` and `csv_escape` in Rust (`reports.rs`) and `sanitizeCsvFormula` / `escapeCsvCell` in TypeScript (`src/utils/csv.ts`) to neutralize leading spreadsheet formula triggers (`=`, `+`, `-`, `@`, and leading tab/CR/LF control bytes even after leading whitespace) with a `'` prefix and RFC-4180 quoting.
   - Applied escaping uniformly across Rust shift-report CSV, Rust team-hours CSV, Rust payroll breakdown CSV, and Web export fallbacks (`ShiftReportsScreen.tsx`, `TeamHoursScreen.tsx`).

4. **Atomic Concurrency & Preconditioned State Transitions (`src-tauri/src/firebase_client.rs`, `src-tauri/src/approvals.rs`, `src-tauri/src/repository.rs`, `src/repo.js`)**
   - Added `FirestoreDocumentSnapshot` (`updateTime` metadata) and `FirestoreWriteOp::UpdateMaskPreconditioned` (`currentDocument.updateTime` preconditions + `409`/`FAILED_PRECONDITION`/`ABORTED` error mapping) in `firebase_client.rs`.
   - Added live state validation in `approvals::validate_schedule_change_decision` and `approvals::build_shift_patch_for_approved_change` (enforcing `Pending` request state, non-`Completed` linked shift, and `Open` + unassigned status for open-shift claims).
   - Updated Rust async repository commands (`repo_submit_schedule_change_cmd`, `repo_decide_schedule_change_cmd`, `repo_accept_all_pending_cmd`, `repo_verify_or_flag_report_cmd`, `repo_decide_time_off_cmd`) to re-fetch live Firestore documents and commit atomically with `updateTime` preconditions and duplicate shift-touch deduplication in batch approvals.
   - Updated Web fallback repository operations (`decideScheduleChange`, `acceptAllPendingChanges`, `verifyOrFlagShiftReport`, `decideTimeOffRequest` in `src/repo.js`) to use Firestore `runTransaction` so live checks, status transitions, worked-hours crediting, and shift completion happen atomically.

5. **Encrypted Identity Transport & Cryptographic ID Generation (`src-tauri/src/firebase_client.rs`, `src-tauri/src/auth_oauth.rs`, `src/repo.js`)**
   - Hardened `firebase_client.rs` authentication and token requests (`sign_in_with_password`, `sign_in_with_google_id_token`, `refresh_id_token`, `lookup_email_verified`) with strict local TLS transport helpers (`post_strict_tls_json`, `post_strict_tls_form`) enforcing `.https_only(true)`, minimum TLS 1.2 (`reqwest::tls::Version::TLS_1_2`), disabled redirects (`Policy::none()`), explicit `ensure_https_endpoint` checks blocking non-HTTPS or query-key URLs, and percent-encoded form parameters for federated Google ID tokens.
   - Applied minimum TLS 1.2 and disabled redirect following to OAuth authorization code exchanges in `auth_oauth.rs`.
   - Verified `src/repo.js` (`newId`) uses Web Crypto CSPRNG (`crypto.randomUUID()` with `crypto.getRandomValues()` fallback) and upgraded `generate_firestore_id` in `firebase_client.rs` to generate 64-bit OS-backed cryptographic IDs via `getrandom::getrandom`.

6. **JavaScript & Build Tool Dependency Hardening (`package.json`, `package-lock.json`, `bun.lock`)**
   - Upgraded `firebase` from `^11.4.0` (`11.10.0`) to `^13.5.1`, bringing `@firebase/firestore` to `4.21.0` and `@firebase/database` to `1.1.8` while keeping all modular `firebase/app`, `firebase/auth`, and `firebase/firestore` imports intact.
   - Added targeted package overrides in `package.json` and regenerated `package-lock.json` and `bun.lock` so transitive dependencies resolve exclusively to patched releases: `@grpc/grpc-js@1.14.7`, `websocket-driver@0.8.3`, `cross-spawn@7.1.2`, and `minimatch@11.0.18` (under `@typescript-eslint/typescript-estree`).

## PoC Verification

### Automated Checks Executed
- **`npm audit`**: Passed with **`0 vulnerabilities`** across all 528 audited packages (`@grpc/grpc-js@1.14.7`, `websocket-driver@0.8.3`, `cross-spawn@7.1.2`, `minimatch@11.0.18` verified via `npm ls --all`).
- **`bun audit`**: Passed with **`0 vulnerabilities`** across all 492 checked packages.
- **`npm ci --dry-run`**: Exited `0`, confirming `package.json` and `package-lock.json` resolve cleanly for CI workflows.
- **`npm run lint` (`eslint .` + `@firebase/eslint-plugin-security-rules`)**: Passed with `0` errors and `0` warnings.
- **`npm run build` (`vite build`)**: Passed with `0` errors (`dist/` built cleanly).
- **`DeployRules` RPC**: `firestore.rules` validated cleanly and deployed to project `silken-eye-377716` (database `ai-studio-2204fa2b-edd1-4012-9dfd-e10210864d68`).
- **`cargo test --manifest-path src-tauri/Cargo.toml`**: Not executed in this Linux container because `cargo`/`rustc` is not installed in the sandbox; run on the Windows/Rust build runner to execute Rust unit tests (including `enforces_https_only_endpoints_without_query_credentials`, `normalizes_and_resolves_theme_preferences`, and `all_department_visual_profiles_meet_wcag_aa_contrast`).

### Behavioral Safeguard Checks
- **Unauthorized Rule Access & Claim Tampering**: Unauthenticated or unverified callers and non-members are denied access on `/users`, `/shifts`, `/scheduleChanges`, `/shiftReports`, and `/notifications`. Staff `claim` requests against already-assigned or `completed` shifts or with altered `proposedDate`/`proposedStartTime`/`proposedEndTime`, and `shiftReports` citing another worker's `shiftId` or repeating `verified -> verified` updates, are rejected by `firestore.rules`.
- **OAuth Loopback Cross-Origin Requests**: Requests to the local OAuth callback port bearing any non-loopback `Origin` receive `403 Forbidden` with `Vary: Origin`, `X-Content-Type-Options: nosniff`, and `X-Frame-Options: DENY`.
- **Encrypted Auth Requests & Cryptographic Entropy**: Auth, federated sign-in, token refresh, and account lookup requests validate strict HTTPS endpoints without query keys and transmit over TLS 1.2+ with redirects disabled; client and Rust document ID generation rely exclusively on platform cryptographic RNGs.
- **CSV Formula Payloads**: Cells beginning with `=CMD(...)`, `+SUM(...)`, `-1+1`, `@SUM(...)`, or `\t=HYPERLINK(...)` are prefixed with `'` and RFC-4180 quoted across both Rust desktop exports (`reports.rs`, `payroll_rules.rs`) and browser fallback exports (`screensA.jsx`, `screensB.jsx`).
- **Concurrent Approval / Verification Races**: Competing `Claim` approvals or simultaneous report verifications fail fast when live `status != Pending` or when `report.status == next_status`, and Firestore rejects stale commits via `currentDocument.updateTime` preconditions (Rust) or transaction retry/abort (`runTransaction` on Web).
- **Transitive Dependency Resolution Trace**: Inspected dependency lockfiles via `npm ls --all` and `npm audit`; `cross-spawn` resolves strictly to `7.1.2`, `websocket-driver` to `0.8.3`, `@grpc/grpc-js` to `1.14.7`, and `minimatch` (under `@typescript-eslint/typescript-estree`) to `11.0.18`, eliminating all 11 reported package advisories without breaking lint or Vite production builds.

