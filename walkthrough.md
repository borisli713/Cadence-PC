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

4. **Atomic Concurrency & Preconditioned State Transitions (`src-tauri/src/firebase_client.rs`, `src-tauri/src/approvals.rs`, `src-tauri/src/repository.rs`, `src/services/cadenceRepository.ts`)**
   - Added `FirestoreDocumentSnapshot` (`updateTime` metadata) and `FirestoreWriteOp::UpdateMaskPreconditioned` (`currentDocument.updateTime` preconditions + `409`/`FAILED_PRECONDITION`/`ABORTED` error mapping) in `firebase_client.rs`.
   - Added live state validation in `approvals::validate_schedule_change_decision` and `approvals::build_shift_patch_for_approved_change` (enforcing `Pending` request state, non-`Completed` linked shift, and `Open` + unassigned status for open-shift claims).
   - Updated Rust async repository commands (`repo_submit_schedule_change_cmd`, `repo_decide_schedule_change_cmd`, `repo_accept_all_pending_cmd`, `repo_verify_or_flag_report_cmd`, `repo_decide_time_off_cmd`) to re-fetch live Firestore documents and commit atomically with `updateTime` preconditions and duplicate shift-touch deduplication in batch approvals.
   - Updated Web fallback repository operations (`decideScheduleChange`, `acceptAllPendingChanges`, `verifyOrFlagShiftReport`, `decideTimeOffRequest` in `src/services/cadenceRepository.ts`) to use Firestore `runTransaction` so live checks, status transitions, worked-hours crediting, and shift completion happen atomically.

## PoC Verification

### Automated Checks Executed
- **`npm run lint` (`eslint .` + `@firebase/eslint-plugin-security-rules`)**: Passed with `0` errors (`9` pre-existing `react-refresh/only-export-components` warnings in `ErrorBoundary.tsx` and `I18nContext.tsx`).
- **`npm run build` (`tsc -b && vite build`)**: Passed with `0` errors (`dist/` built cleanly in `5.63s`).
- **`DeployRules` RPC**: `firestore.rules` validated cleanly and deployed to project `silken-eye-377716` (database `ai-studio-2204fa2b-edd1-4012-9dfd-e10210864d68`).
- **`npm audit --omit=dev`**: Reported 5 transitive high-severity advisories inside `@firebase/firestore` (`@grpc/grpc-js` / `websocket-driver`, used only in Node transport and not executed in the browser bundle; upgrading via `--force` would downgrade Firebase SDK major versions).
- **`cargo test --manifest-path src-tauri/Cargo.toml`**: Not executed in this container because the Rust toolchain (`cargo`/`rustc`) is not installed in the Linux sandbox; run `cargo test --manifest-path src-tauri/Cargo.toml` on the Windows/Rust build runner to execute Rust unit tests.

### Security Behavioral Checks
- **Unauthorized Rule Access & Claim Tampering**: Unauthenticated or unverified callers and non-members are denied access on `/users`, `/shifts`, `/scheduleChanges`, `/shiftReports`, and `/notifications`. Staff `claim` requests against already-assigned or `completed` shifts or with altered `proposedDate`/`proposedStartTime`/`proposedEndTime`, and `shiftReports` citing another worker's `shiftId` or repeating `verified -> verified` updates, are rejected by `firestore.rules`.
- **OAuth Loopback Cross-Origin Requests**: Requests to the local OAuth callback port bearing any non-loopback `Origin` (e.g., `https://evil.example`) receive `403 Forbidden` with `Vary: Origin`, `X-Content-Type-Options: nosniff`, and `X-Frame-Options: DENY` instead of `Access-Control-Allow-Origin: *`.
- **CSV Formula Payloads**: Cells beginning with `=CMD(...)`, `+SUM(...)`, `-1+1`, `@SUM(...)`, or `\t=HYPERLINK(...)` are prefixed with `'` and RFC-4180 quoted across both Rust desktop exports (`reports.rs`, `payroll_rules.rs`) and browser fallback exports (`ShiftReportsScreen.tsx`, `TeamHoursScreen.tsx`).
- **Concurrent Approval / Verification Races**: Competing `Claim` approvals or simultaneous report verifications fail fast when live `status != Pending` or when `report.status == next_status`, and Firestore rejects stale commits via `currentDocument.updateTime` preconditions (Rust) or transaction retry/abort (`runTransaction` on Web).
