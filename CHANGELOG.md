# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The crate follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

The first release is not tagged yet, so these entries describe 0.1.0 as a whole. The list ends with
the changes made to the first draft.

### Added for API 0.126.0

- API 0.126.0: Feature-module 403 refusal codes (`FEATURE_DISABLED_BY_ORGANIZATION_CODE`, `PLAN_REQUIRED_CODE`, `RESELLER_TENANT_FORBIDDEN_CODE`), all mapped to `Error::Permission` and never retried, plus `Problem::feature_module()` helper.
- API 0.126.0: `SearchDecisionsParams` and `SearchRequest` add `spruchkoerper`, `area`, and `sort` (`DecisionSort::Relevance` / `DecisionSort::MostCited` via `Open<DecisionSort>`). `DecisionSearchResults` adds optional `sort`; `DecisionHit`, `Decision`, and `MatchedDecision` add optional `procedural_outcomes` (`ProceduralOutcome`, `ProceduralOutcomeDecidedBy`) and `procedural_outcome_note`.
- API 0.126.0: `GetDecisionParams` adds optional `passages_for` (1–5 claims, serialized as `passages_for[]` on GET) with `passage_for` and `passages_for` setters; `Decision` adds optional `passages_for` (`DecisionPassageClaimMatch`, `DecisionPassageMatch`) and `passages_for_note`. Documented official reporter citation support (`BVerfGE`, corroborated `BGHZ`/`BGHSt`/`BSGE`/`BAGE`/`BFHE`/`BVerwGE`/`BVerfGK`) on `Decisions::get` and `Decisions::get_with`.
- API 0.126.0: `CoverageParams` adds folded facet query parameters `facet_field`, `facet_type`, `facet_norm` (validated as required when `facet_field` is `FacetField::CitedNorms`), and `facet_prefix` (trailing spaces preserved); `CorpusCoverage` adds optional typed facet fields for folded facet responses.
- API 0.126.0: `CreateCitationCheckParams` and `CheckFileRequest` add optional `issue_seal` and `project_id`; `CitationCheckRun` adds optional `verification_seal` (`VerificationSeal`).
- API 0.126.0: `CreateResearchRoomParams` adds optional `project_id`.
- Fixtures and tests: sync `CONTRACT.md` and example JSON bodies from API contract 0.126.0; add error, validation, mock-server, schema, and round-trip tests.

### Added for API 0.125.0

- API 0.123.0: `client.reference_values().search_tatbestandskatalog(params)` (`GET /reference-values/tatbestandskatalog`) and `client.reference_values().get_tatbestandskatalog(tbnr, params)` (`GET /reference-values/tatbestandskatalog/{tbnr}`) for the KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI), with `TatbestandskatalogSearchParams`, `TatbestandskatalogGetParams`, `TatbestandskatalogEntry`, `TatbestandskatalogFilters`, `TatbestandskatalogSource`, `TatbestandskatalogSearchResponse`, and `TatbestandskatalogShowResponse`.
- API 0.123.0: `Statute` widens `cited_statutes` with `FeV`, `StVZO`, `FZV`, `PflVG`, `BKatV`, and `KfzPflVV` (server accepts up to 8 statutes; `Open<Statute>` support kept).
- API 0.124.0: `Norm::treaty` (`NormTreaty`) and nested treaty disclosure types (`NormTreatyWork`, `NormTreatyEdition`, `NormTreatyInstrument`, `NormTreatyStand`, `NormTreatyRelatedInstrument`, `NormTreatyLand`, `NormTreatyVersion`, `NormTreatyOtherEdition`, `NormTreatyServedCopy`) for interstate treaty (Staatsvertrag) responses on `GET /norms/{reference}`, plus `Lifecycle::Superseded`.
- API 0.124.0: `EDITION_NOT_IN_FORCE_CODE` (`edition_not_in_force`, HTTP 422, never retried), `Problem::detail_code()` helper, and documented treaty `not_found` detail codes (`edition_unknown`, `treaty_copy_unavailable`, `treaty_version_not_held`).
- API 0.125.0: `Branch::Patent` documentation updated to cover Bundespatentgericht and EPO Boards of Appeal.
- `examples/agent_tools.rs`: adds `lookup_tatbestand` tool definition and dispatch.
- Fixtures and tests: sync `CONTRACT.md`, example JSON bodies (including `norms.show.treaty.json` and `reference-values.tatbestandskatalog*.json`), and `conformance/bodies/corpus.coverage.not_metered.json` from API contract 0.125.0; update round-trip tests to 16 operations and 17 examples.

### Deprecated for API 0.125.0

- API 0.125.0: `CoverageRange::sources` and `CoverageRange::note` are documented as deprecated (always empty since API 0.125.0); both fields and their types remain unchanged.

### Added for API 0.122.0

- API 0.122.0: `client.guidance().get(reference)` and `client.guidance().get_with(reference, params)` for `GET /guidance/{reference}` to read German administrative tax guidance (BMF letters, Richtlinien, Erlasse). `GetGuidanceParams` supports `section` and `max_chars`. Response struct `Guidance` models all documented fields and preserves unknown keys in `extra`.
- API 0.122.0: `client.research_rooms().create(params)` for `POST /research-rooms`. `CreateResearchRoomParams` supports `question`, `sources`, `name`, `connections`, `order`, `groups`, `curate`, and `confirmed`. Response struct `ResearchRoom` covers both preview and stored shapes and preserves unknown keys in `extra`.
- API 0.122.0: `CrossTypeSearchParams::types` query filter, serialized as `types[]=...`, supporting `laws`, `decisions`, and `guidance`.
- API 0.122.0: Cross-type search response adds `sections.guidance` (`GuidanceHit`) and `section_totals.guidance`.
- API 0.122.0: `GetNormParams::as_of` query parameter (`YYYY-MM-DD`) for historical consolidation checks.
- API 0.122.0: `FacetField` adds `Issuer`, `GuidanceKind`, and `SubjectArea` variants.
- API 0.122.0: `DecisionHit` adds `fundstelle`, `corpus_url`, and `source_url`. `Decision` adds `fundstelle`, `corpus_url`, and `source_url`. `LawHit` adds `fundstelle` and `corpus_url`. `Norm` adds `corpus_url` and `statutes` (`NormStatutes`). `NormVersion` adds `as_of`, `text_held_from`, and `text_held_until`. `Credits` adds `included`, `covered_by`, and `refinements_left`.
- `examples/agent_tools.rs`: adds `get_guidance` and `create_research_room` tool definitions and dispatch.
- Fixtures and tests: sync `CONTRACT.md` and example JSON bodies from API contract 0.122.0; update round-trip tests to 14 operations.

### Added for API 0.96.0

- API 0.96.0, additive: `Credits::api_budget: Option<ApiBudget>` with `cents`, `rate_cents_per_credit` and
  `credits_at_rate`. It is `None` when the organization has no budget and may not load one; the key is then
  absent and the crate writes nothing back. Unknown keys stay in `extra`.
- `Error::InsufficientCredits` gains `reason: Option<Open<InsufficientCreditsReason>>` (`ApiBudgetEmpty`,
  `ApiBudgetNotAvailable`, and `PlanCreditsExhausted`, reserved) and `top_up_url: Option<String>`. A reason this
  crate does not know stays a string in `Open::Other`. It also gains `api_budget: Option<Box<ApiBudget>>`, read from
  the optional `api_budget` object of the 402 problem; `None` when the problem has none.
- `Error::TokenLimitReached` for the 402 `token_limit_reached` of an API key at its credit limit, with `unit`,
  `cap`, `spent`, `resets_at` (the RFC 3339 string as sent) and `settings_url`. It has no `cost` and no
  `balance`. It is never retried and `is_retryable()` is false, like every 402.
- README section "Credits, API budget and limits": plan credits, the optional prepaid API budget, per-key
  limits, and what a program should do for each refusal. `top_up_url` and `settings_url` are for a human
  organization admin; the crate never opens them, and the README says an agent must not.
- `examples/agent_tools.rs`: a 402 error carries `reason` and never a page link, and a pass-through answer drops
  `credits.api_budget`, so a model sees neither.
- Tests: the conformance pack at 106 cases (four new for 0.96.0), a round trip and an unknown-key guard for
  `credits.api_budget`, and a check that no 402 is retried.

### Changed for API 0.96.0

- A 402 `token_limit_reached` is now `Error::TokenLimitReached`. Before this change it arrived as
  `Error::InsufficientCredits` with `cost` and `balance` set to `None`. Code that matched only
  `InsufficientCredits` for every 402 must add the new arm. The enum is `#[non_exhaustive]`, so a `match` with a
  catch-all arm still compiles.

### Added

- Async client `Klaracase` for the Klaracase REST API v1 (API release 0.96.0): decisions, cross-type
  search, norms, data packages, citation checks, citation check documents, corpus coverage and facets.
- Typed responses that keep every unknown key in `extra`, wrapped in `Response<T>` with `meta` and the
  lossless `raw()` JSON. A `null` or a missing key never fails a call that was paid for: lists read
  as empty and optional fields as `None`.
- `Open<E>` for every vocabulary the server may extend (verdicts, run and document statuses, error
  codes, reference types, jurisdictions and more). A known value is a variant, an unknown one stays a
  string and round-trips byte for byte.
- Request parameters as `#[non_exhaustive]` structs with `new()`, consuming setters, `Serialize` and
  `Deserialize` (unknown keys are refused). `None` is never sent; `Some(false)` and `Some(0)` are sent.
- Structural client validation before any request: a blank query, a date that is not `YYYY-MM-DD`, an
  inverted date or Randnummer range, no ids or more than ten, both or neither of `text` and
  `document_id`, a blank file name. Numbers the server owns are never checked.
  `ClientBuilder::client_validation(false)` turns it off.
- Short calls: `decisions().get(id)`, `norms().get(reference)`, `decisions().search(query)` and
  `decisions().citations(id)` as request builders with `send()`, `search(query)` on the client, and the
  long forms `search_with`, `get_with`, `citations_with`.
- Paging: `Pager` with `next_page()`, from `decisions().search(..).pages(max_pages)` and
  `decisions().citations(..).pages(max_pages)`. `max_pages` is required and clamped (10 for a search,
  20 for a citation graph) as a guard against a runaway loop. The walk stops at the first empty page.
- `UploadParams::from_path`, `wait_until_ready(id, timeout)` with `wait_until_ready_with(id,
  WaitParams)`, and `citation_checks().check_file(path)` that uploads, waits and checks.
- Error helpers: `is_retryable()`, `retry_after()`, `status()`, `code()` and `headers()` (never
  `Authorization`). `Error` implements `Serialize` as `{code, status, detail, retry_after_seconds}`.
  `Problem` has typed `candidates`, `successor`, `unit`, `cap` and `resets_at`.
- `Error::ClientValidation`, split from `Error::Configuration`.
- Retries on 429 and 503 for every operation, and on transport errors for GET only.
- A deprecation hook.
- Features `rustls` (default), `native-tls`, `tokio` (default), `log`, `tracing` and `schemars`.
  `tracing` emits a `debug!` event per retry (method, path, status, attempt, wait) and a `warn!` on a
  deprecation. The token is never logged. `schemars` derives `JsonSchema` for the request parameters
  and enums, with a hand implementation for `Open<E>`.
- `examples/agent_tools.rs`: tool definitions from the schemas, dispatch by name, short answers and
  errors as JSON.
- Tests: the 106 shared conformance cases, a round trip of every example answer, zero-request checks
  for validation, and a null-injection test over all response types.
- CI: a test matrix on Linux, macOS and Windows, the minimum Rust version, clippy and docs with all
  features, `native-tls`, `cargo semver-checks`, `cargo deny`, `cargo audit`, `cargo package`, a
  nightly docs.rs build and a nightly direct-minimal-versions run. `make sync-check` compares the
  fixtures with the shared contract folder.

### Docs

- Docs: credit period wording. Credits renew per credit period: the UTC calendar month for free organizations, the paid billing period for subscribers. Unused credits do not roll over. The docs said "calendar month" for every organization.

### Changed

- `Klaracase::new("")` is a configuration error and does not read the environment. Only
  `Klaracase::from_env()` and `ClientBuilder::token_from_env()` do.
- `ResponseMeta::request_duration` covers the final HTTP attempt only, as the design says. The first
  draft documented and measured the whole call including retries.
- Paging the same query within a credit period costs no extra credits. A changed query, filter or
  mode is a new charge. The pager docs and the README say so; the first draft said that every page
  costs credits.
- `Sleeper`, `Clock` and their builder methods are hidden from the rendered docs. They remain
  available as test seams.
- Lower bounds of the dependencies in `Cargo.toml` are raised to versions that build and pass the tests
  (checked with `cargo update -Z direct-minimal-versions`).
- `missing_docs` and broken intra-doc links are denied. docs.rs builds with all features.
