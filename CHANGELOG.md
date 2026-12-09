# Changelog

## 0.5.9

- Qualify service-request list filters with the `service_requests` alias to prevent ambiguous `archived` columns in PostgreSQL.
- Update API release and OpenAPI metadata to `0.5.9`.

## 0.5.8

- Allow any authorized active human to record their own hours on open tasks within their task-write scope, regardless of task assignee or role; completed and terminal tasks remain closed to new work logs.
- Allow an authorized manager or administrator to start a task reserved for them, while keeping unassigned task pickup limited to execution roles.
- Update API release and OpenAPI metadata to `0.5.8`.

## 0.5.7

- Extend ready browser sessions to five days with sliding expiry capped at five days; MFA and account setup challenges retain their short expiry.
- Restrict task execution pickup and work-log changes to developers and technical leads, and reject new work logs for completed or terminal-workflow tasks.
- Exclude completed tasks from member high-priority task lists.
- Update API release and OpenAPI metadata to `0.5.7`.

## 0.5.6

- Instruct MCP task creation to upload supplied images and evidence to the task, or ask before omitting them.
- Clarify that parent tasks cannot complete with unfinished subtasks and that each subtask can be completed independently when authorized and its workflow allows it.
- Update API release and OpenAPI metadata to `0.5.6`.

## 0.5.5

- Expose calendar activities, attendance, leave, holiday, personal work-block and overtime operations through MCP using live capability checks and existing approval policies.
- Allow authorized developers to record their own work-log hours on any task within their current write scope, without requiring assignment to that task.
- Add audited archive and restore actions for service requests and expose them through HTTP and MCP with revision checks.
- Update API release and OpenAPI metadata to `0.5.5`.

## 0.5.4

- Allow personal MCP credentials to publish document versions when the actor's current grants and the credential's project/capability scope authorize `documents:publish`.
- Expose `nexora_document_publish` in MCP tool discovery; the API rechecks current actor grants, key scope, project access and document revisions on every call.
- Update API release and OpenAPI metadata to `0.5.4`.

## 0.5.3

- Resolve personal MCP key capabilities from the owner's current grants on every authentication, so role and permission changes take effect without reissuing credentials.
- Update API release and OpenAPI metadata to `0.5.3`.

## 0.5.2

- Add the formal MCP knowledge-review decision tool for authorized human leaders, with idempotency and revision checks.
- Allow writable personal MCP keys to delegate `approvals:grant` only when the actor currently holds it; other approval actions remain session-only.
- Upgrade the shared job-store runtime to `0.4.1` for deduplicated query-line storage and runtime schema migration.
- Update API release and OpenAPI metadata to `0.5.2`.

## 0.5.1

- Include Git and its HTTPS transport in the API runtime image so repository operations and the production image preflight succeed.
- Bump the API release metadata and OpenAPI version to `0.5.1`.

## 0.5.0

- Added an API task-list filter that excludes completed tasks before counts and pagination.
- Updated API release and OpenAPI metadata to `0.5.0`.

## 0.4.0

- Move snapshot, graph, query, cache, and knowledge runtime persistence behind the versioned `nexora-runtime` package in `nexora-job-store`.
- Allow database connections to use a validated private DNS name or IP only when `allow_remote_host` is explicitly enabled; existing configurations remain loopback-only by default.
- Added the versioned RabbitMQ job wake-up contract and durable publisher topology while keeping PostgreSQL as the job source of truth.
- Added PostgreSQL recovery scans for repository, release, knowledge, daily-analysis, transition, and email work, with coalesced mutation signals and broker reconnect recovery.
- Moved task transition operations onto the shared `nexora-task-workflow` package; API requests now persist durable AI review/rating work and return an accepted response while the knowledge and release workers complete the transition.
- Changed the repository worker to recover pending analysis at startup, consume RabbitMQ wake-ups, drain eligible PostgreSQL jobs, and acknowledge only after processing.
- Removed email delivery from API server startup and added a dedicated notification-worker command with PostgreSQL recovery on startup and broker reconnect.
- Updated API artifact and OpenAPI release metadata to `0.4.0`.

## 0.3.0

- Added global ascending and descending alphabetical ordering to service-request listings before pagination.
- Bound source analysis and cross-language composition by deterministic work budgets; repository analysis now records unsupported or skipped files as `UNKNOWN` while returning a partial snapshot.
- Precompiled lexer rule sets to reduce per-token regular-expression checks, and added graph integrity integration coverage.
- Added persistent account and peer throttling for password login, explicit Argon2id parameters with opportunistic rehashing, and equalized password checks for SSO-only and unknown accounts.
- Bound browser sessions to a 30-minute idle timeout and an eight-hour absolute lifetime.
- Validate passkey request origins against the configured OIDC origin allowlist; added repeatable `--trusted-proxy` configuration for client address resolution.
- Added a branded OIDC callback error page for invalid or expired authorization links.

## 0.2.1

- Align the API build runner and runtime on Ubuntu 24.04 to remove the GLIBC compatibility warning.
- Include Git and its HTTPS transport for automatic repository synchronization.
- Smoke-test the assembled container on pushes and pull requests before publishing the versioned image from main.

## 0.2.0

- Prepared the API runtime for the versioned container release.
- Allowed task commits to be linked when they exist in the repository, regardless of whether they are present in the task branch.
- Removed the edit reason and immutable purpose fields from shared task-type changes while preserving revision checks and audit history.
- Updated the public task-type contract and OpenAPI documentation.

## 0.1.0

- Initial open-source publication of the Nexora Rust API and analysis engine.
