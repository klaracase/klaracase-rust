# Klaracase REST API v1 contract (generated from openapi-v1.json, version 0.126.0)

Base URL: https://klaracase.de/api/v1

Auth: `Authorization: Bearer <token>` (Sanctum personal access token, org-pinned, abilities: search, read, graph, datapackage, citation-check).

Every response carries `X-Klaracase-Api-Release`. Every error is RFC 9457 `application/problem+json`.


## POST /beleggate/check

**Verify an E-Rechnung attachment**

Verifies a German E-Rechnung (XRechnung XML or hybrid ZUGFeRD/Factur-X PDF, up to 15 MB),
appends the verification result to the organization's SHA-256 GoBD hash chain, and returns
canonical UStG/BMF references plus a signed GoBD Pruefprotokoll PDF download URL.


### Responses

- **200** Success
  `application/json` example:
```json
{
 "verdict": "green",
 "checks": {
  "errors": [],
  "warnings": [],
  "visual_warnings": [],
  "tamper_flags": [],
  "attachment_name": "invoice.xml",
  "visual_crosscheck_performed": false,
  "invoice_summary": {
   "doc_type": "invoice",
   "invoice_number": "RE-2026-0001",
   "issue_date": "2026-12-12",
   "currency": "EUR",
   "total_gross_cents": 11900,
   "erechnung_format": "xrechnung",
   "erechnung_profile": "EN16931"
  }
 },
 "ustg_bmf_links": [
  {
   "citation": "§ 14 UStG",
   "title": "Ausstellung von Rechnungen und Pflichtangaben fuer E-Rechnungen",
   "url": "https://klaracase.de/api/v1/norms/%C2%A7%2014%20UStG",
   "reason": "Gesetzliche Grundlage fuer elektronische Rechnungen im strukturierten Format (EN 16931)."
  }
 ],
 "protocol_id": "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b",
 "chain_hash": "a3f4c890123456789abcdef0123456789abcdef0123456789abcdef012345678",
 "prev_hash": "0000000000000000000000000000000000000000000000000000000000000000",
 "payload_sha256": "b7e2109876543210fedcba9876543210fedcba9876543210fedcba9876543210",
 "seq": 1,
 "checked_at": "2026-12-12T15:00:00+00:00",
 "protocol_pdf_url": "https://klaracase.de/beleggate/protocols/0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b/pdf?expires=1797091200&signature=example",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 18,
  "included": false,
  "covered_by": null
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `beleggate:check` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "beleggate:check"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected id is invalid.",
 "code": "validation_failed",
 "errors": {
  "id": [
   "The selected id is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```

## POST /citation-checks

**Check the citations in a text**

Verifies every court-decision and statute citation in a German legal text against the corpus
and answers one verdict per citation, with offsets into your text: the REST twin of the MCP
tool `check_citations`. Synchronous: the answer is the finished run. Send the text as
`text`, or the `document_id` of an upload whose `status` is `ready`. Priced by length, from
5 credits; an upload's `quoted_credits` names the price before you check it. A text longer
than the cap is refused before any charge, and the same text checked again in the credit period costs
nothing more.


### Request body

Content-Type: `application/json`

- `text` (string): The German legal text to verify, e.g. a Schriftsatz paragraph citing "§ 573 BGB" and "VIII ZR 232/15" (min 50 characters, max 20000; longer documents are checked in the Citation Check of the web app). The length is a floor, not the gate: the text must also look like German legal text. Response offsets are Unicode codepoint offsets into THIS exact string.
- `reference_date` (string): OPTIONAL document date, ISO `YYYY-MM-DD`, e.g. "2016-12-14". It is applied to every statute citation whose own sentence names no date; a sentence that states its own date always wins. It gates the pre-reform-numbering advisory and changes no verdict. Each finding reports which date it used in `evidence.citation_date_source` (`sentence` | `reference_date` | `none`).
- `issue_seal` (boolean): OPTIONAL (default false). Set true to also issue an append-only, zero-PII verify.klaracase.de verification seal (`mode: mcp_corpus_only`, corpus-only scope) for the checked text at 0 extra credits.
- `project_id` (string): Optional workspace project UUID to link this citation check run to.
- `document_id` (string): The id of an upload whose `status` is `ready` (POST /citation-checks takes this or `text`, never both). The check consumes the upload.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "id": "0193b0c5-1a2b-7c3d-8e4f-5a6b7c8d9e0f",
 "status": "complete",
 "source": "api_v1",
 "progress": {
  "citations_total": 2,
  "citations_checked": 2,
  "unique_citations_total": 2
 },
 "verdict_counts": {
  "verified_corpus": 1,
  "not_found": 1
 },
 "partial": false,
 "unverified_count": 0,
 "reason_counts": [
  {
   "category": "statute_unknown",
   "count": 1
  }
 ],
 "unique_citations": [
  {
   "key_basis": "matched_decision",
   "target_artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "canonical": "BGH 1 StR 185/01",
   "spellings": [
    "BGH, Urt. v. 15.11.2001 – 1 StR 185/01"
   ],
   "occurrences": 1,
   "verdict": "verified_corpus",
   "reference_type": "case"
  },
  {
   "key_basis": "canonical",
   "target_artifact_id": null,
   "canonical": "§ 266a Abs. 9 StGB",
   "spellings": [
    "§ 266a Abs. 9 StGB"
   ],
   "occurrences": 1,
   "verdict": "not_found",
   "reference_type": "statute"
  }
 ],
 "extraction": {
  "detected": 2,
  "dropped": 0,
  "dropped_unreadable": 0,
  "dropped_truncation": 0,
  "dropped_trailing_noun": 0,
  "dropped_stacked_subdivision": 0,
  "dropped_refused_collision": 0,
  "dropped_by_token": [],
  "dropped_unreadable_texts": [],
  "refused_contract_collision": [],
  "not_verifiable": 0,
  "not_verifiable_by_type": [],
  "possible_citations_unparsed": 0,
  "possible_citations_unparsed_texts": []
 },
 "notes": [],
 "findings_unavailable_reason": null,
 "findings_purged_at": null,
 "findings": [
  {
   "id": "0193b0c5-2b3c-7d4e-9f50-6b7c8d9e0f1a",
   "raw_text": "BGH, Urt. v. 15.11.2001 – 1 StR 185/01",
   "canonical": "BGH 1 StR 185/01",
   "type": "case",
   "role": null,
   "verdict": "verified_corpus",
   "external_status": "skipped",
   "start_offset": 118,
   "end_offset": 157,
   "occurrence_index": 0,
   "confidence": null,
   "matched_decision": {
    "artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
    "ecli": "ECLI:DE:BGH:2001:151101U1STR185.01.0",
    "court": "BGH",
    "date": "2001-11-15"
   },
   "subdivision_check": "not_checked",
   "subdivision_advisory": null,
   "check_scope": {
    "subdivision": "not_applicable",
    "article_text_available": null,
    "article_text_read": false,
    "court": "checked"
   },
   "ambiguity_advisory": null,
   "coverage": null,
   "coverage_boundary": null,
   "coverage_advisory": null,
   "evidence": {
    "reason": "exact_match",
    "match_strength": "exact"
   },
   "disputed_at": null
  }
 ],
 "submitted_at": "2026-10-01T10:00:00+00:00",
 "completed_at": "2026-10-01T10:00:00+00:00",
 "created_at": "2026-10-01T10:00:00+00:00",
 "payload_truncated": false,
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 5,
  "credits_remaining": 18
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 5 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 5,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `citation-check` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "citation-check"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected text is invalid.",
 "code": "validation_failed",
 "errors": {
  "text": [
   "The selected text is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /citation-checks/{run}

**Read a citation check run**

A run made through the API by your organization, read back by its id. Free.


### Responses

- **200** Success
  `application/json` example:
```json
{
 "id": "0193b0c5-1a2b-7c3d-8e4f-5a6b7c8d9e0f",
 "status": "complete",
 "source": "api_v1",
 "progress": {
  "citations_total": 2,
  "citations_checked": 2,
  "unique_citations_total": 2
 },
 "verdict_counts": {
  "verified_corpus": 1,
  "not_found": 1
 },
 "partial": false,
 "unverified_count": 0,
 "reason_counts": [
  {
   "category": "statute_unknown",
   "count": 1
  }
 ],
 "unique_citations": [
  {
   "key_basis": "matched_decision",
   "target_artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "canonical": "BGH 1 StR 185/01",
   "spellings": [
    "BGH, Urt. v. 15.11.2001 – 1 StR 185/01"
   ],
   "occurrences": 1,
   "verdict": "verified_corpus",
   "reference_type": "case"
  },
  {
   "key_basis": "canonical",
   "target_artifact_id": null,
   "canonical": "§ 266a Abs. 9 StGB",
   "spellings": [
    "§ 266a Abs. 9 StGB"
   ],
   "occurrences": 1,
   "verdict": "not_found",
   "reference_type": "statute"
  }
 ],
 "extraction": {
  "detected": 2,
  "dropped": 0,
  "dropped_unreadable": 0,
  "dropped_truncation": 0,
  "dropped_trailing_noun": 0,
  "dropped_stacked_subdivision": 0,
  "dropped_refused_collision": 0,
  "dropped_by_token": [],
  "dropped_unreadable_texts": [],
  "refused_contract_collision": [],
  "not_verifiable": 0,
  "not_verifiable_by_type": [],
  "possible_citations_unparsed": 0,
  "possible_citations_unparsed_texts": []
 },
 "notes": [],
 "findings_unavailable_reason": null,
 "findings_purged_at": null,
 "findings": [
  {
   "id": "0193b0c5-2b3c-7d4e-9f50-6b7c8d9e0f1a",
   "raw_text": "BGH, Urt. v. 15.11.2001 – 1 StR 185/01",
   "canonical": "BGH 1 StR 185/01",
   "type": "case",
   "role": null,
   "verdict": "verified_corpus",
   "external_status": "skipped",
   "start_offset": 118,
   "end_offset": 157,
   "occurrence_index": 0,
   "confidence": null,
   "matched_decision": {
    "artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
    "ecli": "ECLI:DE:BGH:2001:151101U1STR185.01.0",
    "court": "BGH",
    "date": "2001-11-15"
   },
   "subdivision_check": "not_checked",
   "subdivision_advisory": null,
   "check_scope": {
    "subdivision": "not_applicable",
    "article_text_available": null,
    "article_text_read": false,
    "court": "checked"
   },
   "ambiguity_advisory": null,
   "coverage": null,
   "coverage_boundary": null,
   "coverage_advisory": null,
   "evidence": {
    "reason": "exact_match",
    "match_strength": "exact"
   },
   "disputed_at": null
  }
 ],
 "submitted_at": "2026-10-01T10:00:00+00:00",
 "completed_at": "2026-10-01T10:00:00+00:00",
 "created_at": "2026-10-01T10:00:00+00:00",
 "payload_truncated": false,
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 18
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `citation-check` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "citation-check"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected id is invalid.",
 "code": "validation_failed",
 "errors": {
  "id": [
   "The selected id is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```

## POST /citation-check-documents

**Upload a document to check**

Uploads a PDF, DOCX, Markdown or text file (up to 25 MB) as `multipart/form-data` in the
field `file`. Its text is extracted in the background: the answer is 202, and you poll the
upload until `status` is `ready`, then check it with `POST /citation-checks` and its
`document_id`. Free; your organization's upload quota applies.


### Request body

Content-Type: `multipart/form-data`

- `file` (string required): The document: PDF, DOCX, Markdown or plain text, up to 25 MB, sent as multipart/form-data.

### Responses

- **202** Accepted
  `application/json` example:
```json
{
 "id": "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b",
 "filename": "schriftsatz.pdf",
 "format": "pdf",
 "status": "uploaded",
 "char_count": null,
 "page_count": null,
 "pages_without_text_layer": null,
 "check_max_chars": 20000,
 "quoted_credits": null,
 "error_code": null,
 "expires_at": "2026-10-02T10:00:00+00:00",
 "created_at": "2026-10-01T10:00:00+00:00",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 18
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `citation-check` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "citation-check"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected file is invalid.",
 "code": "validation_failed",
 "errors": {
  "file": [
   "The selected file is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```

## GET /citation-check-documents/{document}

**Read an upload**

The status of an upload by its id: `char_count` and `quoted_credits` once its text is
extracted, an `error_code` if extraction failed. The extracted text itself is never served.
Free.


### Responses

- **200** Success
  `application/json` example:
```json
{
 "id": "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b",
 "filename": "schriftsatz.pdf",
 "format": "pdf",
 "status": "ready",
 "char_count": 14830,
 "page_count": 6,
 "pages_without_text_layer": 0,
 "check_max_chars": 20000,
 "quoted_credits": 2,
 "error_code": null,
 "expires_at": "2026-10-02T10:00:00+00:00",
 "created_at": "2026-10-01T10:00:00+00:00",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 18
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `citation-check` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "citation-check"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected id is invalid.",
 "code": "validation_failed",
 "errors": {
  "id": [
   "The selected id is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```

## GET /decisions/{id}/citations

**Citation graph of a decision**

The decisions one decision cites and the decisions citing it, paged, the REST twin of the
MCP tool `get_citation_graph`. Three credits per decision per credit period,
whatever the direction, depth or page; paging is free.


### Parameters

- `direction` (query, string enum[outgoing, incoming, both]) nullable: "outgoing" = decisions this one cites (references), "incoming" = decisions citing this one (referenced_by), "both" (default) = both directions.
- `depth` (query, integer enum[1, 2]) nullable: 1 or 2. 1 (default) = direct neighbours; 2 = neighbours of neighbours, capped at 50 distinct neighbour decisions besides the source and served as a bounded sample.
- `court` (query, string) nullable: Optional disambiguator for an Aktenzeichen `id`: the canonical court short form, e.g. "BVerfG" or "OLG Hamm". Ignored for UUID lookups.
- `date` (query, string) nullable: Optional disambiguator for an Aktenzeichen `id`: the decision date in YYYY-MM-DD, e.g. "2018-04-11".
- `page` (query, integer) nullable: 1-based page, e.g. 2 (default 1), over the SOURCE decision's neighbour lists, 25 distinct decisions per direction, up to page 20. Defined at depth 1 only.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "source": {
  "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
  "aktenzeichen": "1 StR 185/01",
  "court": "BGH",
  "date": "2001-11-15"
 },
 "references": [
  {
   "reference_canonical": "BGH 1 StR 50/15",
   "reference_role": "leitentscheidung",
   "resolution_status": "resolved",
   "in_corpus": true,
   "corpus": {
    "artifact_id": "0193b0c4-6a2d-7c4e-8f10-2b3c4d5e6f70",
    "court": "BGH",
    "date": "2015-03-12",
    "az": "1 StR 50/15",
    "document_type": "Urteil",
    "ecli": null,
    "corpus_url": "https://klaracase.de/decisions/0193b0c4-6a2d-7c4e-8f10-2b3c4d5e6f70"
   },
   "from_artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "hop": 1
  }
 ],
 "referenced_by": [
  {
   "reference_canonical": "BGH 1 StR 185/01",
   "reference_role": null,
   "resolution_status": "resolved",
   "in_corpus": true,
   "corpus": {
    "artifact_id": "0193b0c4-7b3e-7d5f-9a21-3c4d5e6f7a81",
    "court": "BGH",
    "date": "2022-06-08",
    "az": "4 StR 200/22",
    "document_type": "Beschluss",
    "ecli": null,
    "corpus_url": "https://klaracase.de/decisions/0193b0c4-7b3e-7d5f-9a21-3c4d5e6f7a81"
   },
   "from_artifact_id": "0193b0c4-7b3e-7d5f-9a21-3c4d5e6f7a81",
   "hop": 1
  }
 ],
 "served_direction": "both",
 "served_references_total": 1,
 "served_referenced_by_total": 1,
 "references_total": 1,
 "references_resolved_total": 1,
 "referenced_by_total": 1,
 "references_unresolved_total": 0,
 "references_withheld_reasons": [],
 "totals_scope": "source_decision_hop_1",
 "per_direction_cap": 25,
 "unresolved_cap": 25,
 "node_cap": 50,
 "truncated": false,
 "nodes_omitted": 0,
 "payload_truncated": false,
 "pagination": {
  "page": 1,
  "page_size": 25,
  "max_page": 20,
  "reachable_distinct_max": 500,
  "references_pages": 1,
  "referenced_by_pages": 1,
  "has_more_references": false,
  "has_more_referenced_by": false,
  "applies_at_depth": 1
 },
 "fortgeltung_checked": false,
 "fortgeltung_note": "Rechtskraft/Fortgeltung (whether a decision is still good law) is NOT checked. A decision returned here may have been quashed or superseded on appeal, and the ABSENCE of any such note is not evidence that it still stands.",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 3,
  "credits_remaining": 25
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 3 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 3,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `graph` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "graph"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected direction is invalid.",
 "code": "validation_failed",
 "errors": {
  "direction": [
   "The selected direction is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /corpus/coverage

**Corpus coverage**

What the corpus holds: per Gerichtsbarkeit and per court, the number of decisions and the
earliest and latest decision date, the REST twin of the MCP tool `corpus_coverage`. Free.
The figures in the example are illustrative.


### Parameters

- `branch` (query, string enum[ordentlich, verwaltung, sozial, arbeit, finanz, verfassung, patent, unbekannt]) nullable: Scope coverage to one Gerichtsbarkeit slug, e.g. "finanz". Court jurisdiction only: "patent" covers Bundespatentgericht and EPO Boards of Appeal.
- `top` (query, integer) nullable: Cap on per-court rows, busiest first (default 20, max 100).
- `facet_field` (query, string enum[court_name, court_branch, document_type, jurisdiction, law_type, issuer, guidance_kind, subject_area, cited_norms]) nullable: Optional: return indexed filter values for one field instead of coverage totals (e.g. "court_name", "cited_norms"). "cited_norms" requires `facet_norm`.
- `facet_type` (query, string enum[decision, law]) nullable: Optional artifact scope for `facet_field`: "decision" or "law".
- `facet_norm` (query, string) nullable: Required with `facet_field="cited_norms"`: norm family to list, e.g. "§ 543 BGB".
- `facet_prefix` (query, string) nullable: Optional case-insensitive prefix filter for `facet_field` (trailing space counts, e.g. "AG ").

### Responses

- **200** Success
  `application/json` example:
```json
{
 "total_decisions": {
  "value": 100000,
  "is_floor": false
 },
 "branches": [
  {
   "branch": "ordentlich",
   "count": {
    "value": 60000,
    "is_floor": false
   },
   "earliest": "1950-10",
   "latest": "2026-09",
   "court_founding_year": 1950,
   "court_founding_basis": "branch_wide_weakest_court_floor",
   "has_dates_below_floor": false,
   "instance_mix": {
    "federal": {
     "value": 25000,
     "is_floor": false
    },
    "appellate": {
     "value": 20000,
     "is_floor": false
    },
    "first_instance_and_regional": {
     "value": 15000,
     "is_floor": false
    },
    "other": {
     "value": 0,
     "is_floor": false
    },
    "note": "Instanzmix: 42% Bundesgerichte, 33% Obergerichte, 25% Eingangs- und Landgerichte. …"
   },
   "top_courts": [
    {
     "court": "BGH",
     "count": {
      "value": 25000,
      "is_floor": false
     },
     "earliest": "1950-10",
     "latest": "2026-09"
    }
   ]
  }
 ],
 "courts": [
  {
   "court": "BGH",
   "branch": "ordentlich",
   "count": {
    "value": 25000,
    "is_floor": false
   },
   "earliest": "1950-10",
   "latest": "2026-09",
   "court_founding_year": 1950,
   "court_founding_basis": "court_floor",
   "has_dates_below_floor": false
  }
 ],
 "courts_returned": 20,
 "courts_total": 400,
 "corpus_floors": "Earliest decision we hold per Gerichtsbarkeit … ordentlich 1950+. …",
 "coverage_ranges": {
  "note": "The ingestion boundary every `out_of_coverage` verdict is decided against. …",
  "scope": "all",
  "verified_at": "2026-08-13",
  "ranges": [
   {
    "bucket": "BGH_STRAFRECHT",
    "court": "BGH",
    "label": "BGH Strafsachen",
    "from": "1950-10-02",
    "until": null,
    "sources": [],
    "exhaustive": true,
    "ocr": true,
    "note": "",
    "holdings_earliest": null
   }
  ]
 },
 "as_of": "2026-10-01T09:58:12+00:00",
 "filter_coverage_caveats": "Three known blind spots, all on scanned decisions. …",
 "law_coverage": {
  "note": "The law texts behind the citation check are German federal statutes, plus the EU and international instruments listed beside this note. …",
  "eu": [
   "AEUV",
   "DSGVO"
  ],
  "international": [
   "EMRK"
  ]
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 30
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected branch is invalid.",
 "code": "validation_failed",
 "errors": {
  "branch": [
   "The selected branch is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /corpus/facets/{field}

**Filter values of a field**

The values the index holds for a filterable field, with counts, so a search filter uses
values that exist: the REST twin of the MCP tool `list_facets`. Free. The figures in the
example are illustrative.


### Parameters

- `type` (query, string enum[decision, law]) nullable: Restrict the counts to one artifact type, "decision" or "law". Omit to count across both. Ignored for field="cited_norms".
- `norm` (query, string) nullable: Required with field="cited_norms", ignored otherwise: the norm whose family to list, e.g. "§ 543 BGB". Canonicalized before use and echoed back.
- `prefix` (query, string) nullable: Case-insensitive prefix filter on the facet value. A trailing space counts: prefix="AG " excludes "AGH Niedersachsen", prefix="AG" keeps it.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "field": "court_name",
 "applies_to": "DECISION",
 "values": {
  "BGH": {
   "value": 90000,
   "is_floor": false
  },
  "BVerfG": {
   "value": 20000,
   "is_floor": false
  },
  "BVerwG": {
   "value": 15000,
   "is_floor": false
  }
 },
 "total_values": 3,
 "truncated": false,
 "value_limit": 500,
 "count_basis": "indexed_passages",
 "as_of": "2026-10-01T09:40:00+00:00",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 30
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected type is invalid.",
 "code": "validation_failed",
 "errors": {
  "type": [
   "The selected type is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## POST /datapackages

**Assemble a datapackage**

Up to ten decisions with their outgoing citation edges in one structured payload, as
grounded context for a language model: the REST twin of the MCP tool `assemble_datapackage`.
One credit per decision in the package, per set of decisions and options per
credit period. A full-text package also includes single-decision reads for each decision returned in full, so a
later read of one is free in the same period.


### Request body

Content-Type: `application/json`

- `ids` (array of string required): 1-10 decision ids. Order matters: the response budget drops decisions from the END. Duplicates collapse into one decision; `requested`, `included` and `deduped` report that.
- `include_citations` (boolean): Include each decision's outgoing citation edges: true (default) or false.
- `full_text` (boolean): Serve whole judgments instead of ~700-character excerpts: true or false (default). Token-heavy; excerpts plus targeted get_decision calls are the lighter alternative.
- `max_chars` (integer): Per-decision text cap when `full_text` is true, e.g. 20000 (default 60000, minimum 500, maximum 200000). A ceiling, not a guarantee: the response budget outranks it.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "decisions": [
  {
   "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "aktenzeichen": "1 StR 185/01",
   "court": "BGH",
   "date": "2001-11-15",
   "document_type": "Urteil",
   "ecli": "ECLI:DE:BGH:2001:151101U1STR185.01.0",
   "jurisdiction": "DE",
   "excerpt": "Tenor … Gründe: I. Der Angeklagte war Geschäftsführer …",
   "excerpt_span": "document_start",
   "text_length": 48213,
   "truncated": true,
   "fortgeltung_checked": false,
   "fortgeltung_note": "Rechtskraft/Fortgeltung (whether a decision is still good law) is NOT checked. A decision returned here may have been quashed or superseded on appeal, and the ABSENCE of any such note is not evidence that it still stands."
  }
 ],
 "citation_edges": [
  {
   "reference_canonical": "BGH 1 StR 50/15",
   "reference_role": "leitentscheidung",
   "resolution_status": "resolved",
   "in_corpus": true,
   "corpus": {
    "artifact_id": "0193b0c4-6a2d-7c4e-8f10-2b3c4d5e6f70",
    "court": "BGH",
    "date": "2015-03-12",
    "az": "1 StR 50/15",
    "document_type": "Urteil",
    "ecli": null,
    "corpus_url": "https://klaracase.de/decisions/0193b0c4-6a2d-7c4e-8f10-2b3c4d5e6f70"
   },
   "from_artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d"
  }
 ],
 "edge_accounting": [
  {
   "from_artifact_id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "unit": "edge_rows",
   "edges_total": 1,
   "edges_included": 1,
   "edges_resolved_included": 1,
   "edges_unresolved_included": 0,
   "edges_resolved_total": 1,
   "edges_unresolved_total": 0,
   "targets_resolved_included": 1,
   "targets_resolved_total": 1
  }
 ],
 "per_source_resolved_target_cap": 25,
 "per_source_unresolved_edge_row_cap": 25,
 "requested": 1,
 "included": 1,
 "deduped": 0,
 "text_mode": "excerpt",
 "max_chars": 700,
 "truncated": false,
 "payload_truncated": false,
 "assembled_at": "2026-10-01T10:00:00+00:00",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 5,
  "credits_remaining": 20
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 10 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 10,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `datapackage` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "datapackage"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected ids is invalid.",
 "code": "validation_failed",
 "errors": {
  "ids": [
   "The selected ids is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /decisions/{id}

**Read a decision**

One decision's full text, or a named section or a Randnummer window of it, with its
metadata: the REST twin of the MCP tool `get_decision`. Two credits per decision per credit period;
reading it again, in any slice, costs nothing more.


### Parameters

- `max_chars` (query, integer) nullable: Maximum characters of text to return, e.g. 8000 (default 40000, minimum 500).
- `rn_from` (query, integer) nullable: Optional range start: the first Randnummer to return, e.g. 12. The span served can be wider than asked; it is reported in `returned_range`.
- `rn_to` (query, integer) nullable: Optional range end: the highest Randnummer to return (inclusive), e.g. 18. Must be >= rn_from.
- `section` (query, string) nullable: Optional named section instead of the whole text, e.g. "Leitsatz". One of: Tenor, Leitsatz, Tatbestand, Gründe (case-insensitive). `available_sections` lists the sections a decision has.
- `court` (query, string) nullable: Optional disambiguator for an Aktenzeichen `id`: the court short form, e.g. "BGH". Matched as a whole-word prefix. Ignored for UUID lookups.
- `date` (query, string) nullable: Optional disambiguator for an Aktenzeichen `id`: the decision date in YYYY-MM-DD, e.g. "2018-04-11".
- `passages_for` (query, required, array of string): Optional 1-5 claims: returns top verbatim passages with Randnummer/section anchors located locally inside this decision (same 2-credit unlock; follow-up calls on the same decision cost 0).

### Responses

- **200** Success
  `application/json` example:
```json
{
 "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
 "aktenzeichen": "1 StR 185/01",
 "court": "BGH",
 "date": "2001-11-15",
 "fundstelle": "BGH, Urt. v. 15.11.2001 – 1 StR 185/01",
 "corpus_url": "https://klaracase.de/decisions/0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
 "source_url": "https://www.rechtsprechung-im-internet.de/jportal/?quelle=jlink&docid=KORE300542001&psml=bsjrsprod.psml&max=true",
 "jurisdiction": "DE",
 "metadata": {
  "document_type": "Urteil",
  "ecli": "ECLI:DE:BGH:2001:151101U1STR185.01.0",
  "file_numbers": [
   "1 StR 185/01"
  ]
 },
 "fortgeltung_checked": false,
 "fortgeltung_note": "Rechtskraft/Fortgeltung (whether a decision is still good law) is NOT checked. A decision returned here may have been quashed or superseded on appeal, and the ABSENCE of any such note is not evidence that it still stands.",
 "full_text": "Tenor … Gründe: I. … 21 Die Revision ist unbegründet …",
 "text_length": 48213,
 "truncated": true,
 "rn_source": "printed",
 "rn_source_note": "The Randnummern are the court's own printed numbers.",
 "available_sections": [
  "Tenor",
  "Gründe"
 ],
 "available_range": {
  "rn_from": 1,
  "rn_to": 64,
  "rn_source": "printed"
 },
 "available_range_scope": "decision",
 "has_rn_anchors": true,
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 2,
  "credits_remaining": 27
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 2 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 2,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected max_chars is invalid.",
 "code": "validation_failed",
 "errors": {
  "max_chars": [
   "The selected max_chars is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /guidance/{reference}

**Read a guidance text**

One German administrative guidance text by its citation: a BMF letter whole, or one section
of a set such as the EStR or the UStAE, with its version, its source and the attribution
line of the source: the REST twin of the MCP tool `get_guidance`. One credit per letter or
section per credit period; reading it again costs nothing more. A set named without a
section answers its contents free.


### Parameters

- `section` (query, string) nullable: Optional anchor inside a set the reference names whole, e.g. "R 4.5" or "Abschn. 3.1".
- `max_chars` (query, integer) nullable: Maximum characters of text to return (default 40000, minimum 500).

### Responses

- **200** Success
  `application/json` example:
```json
{
 "id": "01a1af08-3e92-7003-a911-da35965dec12",
 "artifact_type": "ADMIN_GUIDANCE",
 "requested_reference": "R 4.5 EStR",
 "fundstelle": "R 4.5 EStR",
 "title": "Einkommensteuer-Richtlinien 2012",
 "abbreviation": "EStR",
 "issuer": "BMF",
 "guidance_kind": "directive",
 "issued_at": "2012-12-16",
 "reference_number": null,
 "gazette_cite": "BStBl I 2012 Sondernummer 1",
 "subject_area": "Einkommensteuer",
 "subject_area_label": "Einkommensteuer",
 "valid_from": "2012-01-01",
 "lifecycle": "current",
 "lifecycle_basis": "none_recorded",
 "supersedes": null,
 "superseded_by": null,
 "source_url": "https://esth.bundesfinanzministerium.de/lsth/2024/A-Einkommensteuergesetz/II-Einkommen/2-Steuerfreie-Einnahmen/Paragraf-4/r4.5.html",
 "corpus_url": "https://klaracase.de/guidance/01a1af08-3e92-7003-a911-da35965dec12#anchor-r-4-5",
 "attribution": "Bundesministerium der Finanzen, Amtliche Handbücher (…bundesfinanzministerium.de)",
 "scope": "section",
 "section": {
  "anchor": "R 4.5",
  "title": "Einnahmenüberschussrechnung"
 },
 "text": "(1) Der Steuerpflichtige kann als Gewinn den Überschuss der Betriebseinnahmen über die Betriebsausgaben ansetzen, wenn er auf Grund gesetzlicher Vorschriften nicht verpflichtet ist, Bücher zu führen und regelmäßig Abschlüsse zu machen.\n\n(2) Bei der Gewinnermittlung nach § 4 Abs. 3 EStG sind die Betriebseinnahmen und die Betriebsausgaben nach den Grundsätzen des § 11 EStG zu erfassen.",
 "text_length": 386,
 "truncated": false,
 "version": {
  "id": "01a1af08-3ea6-72d0-93a8-60822d418bc9",
  "source_fetched_at": "2026-10-28T03:12:00Z",
  "text_held_from": "2026-10-28",
  "text_held_until": null
 },
 "links": {
  "self_url": "/api/v1/guidance/01a1af08-3e92-7003-a911-da35965dec12?section=R%204.5"
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 1,
  "credits_remaining": 19,
  "included": false,
  "covered_by": null
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 1 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 1,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected section is invalid.",
 "code": "validation_failed",
 "errors": {
  "section": [
   "The selected section is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /norms/{reference}

**Read a norm**

The full current text of one German federal, EU or interstate treaty (Staatsvertrag) norm by
its citation, with the version it was served from, its neighbours and the decisions that cite
it: the REST twin of the MCP tool `get_norm`. Interstate treaty answers also carry a `treaty`
disclosure block naming the edition, participating Länder and served reference Land copy.
Costs no credit; each plan has a daily allowance of statute reads, and reading the same norm
again on the same day does not count against it.


### Parameters

- `references` (query, required, array of string): 1-10 statute citations to fetch in one call, e.g. ["§ 535 BGB", "§ 536 BGB", "§ 573 BGB"]. Counts 1 per unique newly served norm.
- `jurisdiction` (query, string) nullable: DE or EU, e.g. "EU"; only read when the abbreviation is ambiguous.
- `as_of` (query, string) nullable: Optional YYYY-MM-DD, e.g. "2020-01-01": the text we held that day, not the one in force.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "reference": "§ 535 BGB",
 "requested_reference": "§ 535 Abs. 1 BGB",
 "corpus_url": "https://klaracase.de/laws/0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
 "law": {
  "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
  "abbreviation": "BGB",
  "source_abbreviation": "BGB",
  "official_name": "Bürgerliches Gesetzbuch",
  "law_level": "BUND",
  "jurisdiction": "DE",
  "source_url": "https://www.gesetze-im-internet.de/bgb/",
  "upstream_status": "confirmed",
  "upstream_last_seen_at": "2026-10-05T04:17:00Z",
  "upstream_missing_since": null
 },
 "norm": {
  "number": "§ 535",
  "title": "Inhalt und Hauptpflichten des Mietvertrags",
  "lifecycle": "current",
  "text": "(1) Durch den Mietvertrag wird der Vermieter verpflichtet, dem Mieter den Gebrauch der Mietsache während der Mietzeit zu gewähren. …\n(2) Der Mieter ist verpflichtet, dem Vermieter die vereinbarte Miete zu entrichten.",
  "absatz_identifiers": [
   "1",
   "2"
  ],
  "chars": 612
 },
 "requested_qualifiers": [
  {
   "type": "Abs.",
   "value": "1",
   "checked": true,
   "present": true
  }
 ],
 "version": {
  "id": "0193b0c4-aaaa-7a2b-9c3d-4e5f6a7b8c9d",
  "last_amendment_date": "2024-12-20",
  "last_amendment_date_basis": "source_stand",
  "source_fetched_at": "2026-10-05T04:17:00Z",
  "source_last_seen_at": "2026-10-05T04:17:00Z",
  "as_of": null,
  "text_held_from": "2026-10-05",
  "text_held_until": null
 },
 "neighbours": {
  "previous": "§ 534 BGB",
  "next": "§ 536 BGB"
 },
 "links": {
  "decisions_citing": {
   "tool": "search_decisions",
   "arguments": {
    "cited_norm": "§ 535 BGB"
   }
  },
  "decisions_citing_url": "/api/v1/decisions/search?cited_norm=%C2%A7%20535%20BGB",
  "self_url": "/api/v1/norms/%C2%A7%20535%20BGB"
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 27
 },
 "statutes": {
  "remaining": 299,
  "cap": 300,
  "resets_at": "2026-10-06T00:00:00+02:00",
  "scope": "user"
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected references is invalid.",
 "code": "validation_failed",
 "errors": {
  "references": [
   "The selected references is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /reference-values/tatbestandskatalog

**Search the KBA Tatbestandskatalog (BT-KAT-OWI)**

Look up German traffic offence codes (Tatbestandsnummer, TBNR), Regelsatz fines in EUR,
FAER points, driving bans, probation categories and cited norms from the KBA
Bundeseinheitlicher Tatbestandskatalog: the REST twin of the MCP tool `lookup_tatbestand`.
Free (0 credits). Every answer carries the mandatory KBA attribution and source URL.


### Parameters

- `tbnr` (query, string) nullable: Optional 6-digit Tatbestandsnummer (TBNR), e.g. "141712". Required when `query` is omitted.
- `query` (query, string) nullable: Optional German keyword or norm search (2 to 200 chars), e.g. "Rotlicht" or "§ 23 StVO". Required when `tbnr` is omitted.
- `as_of` (query, string) nullable: Optional YYYY-MM-DD date (not in the future): return entries valid on that date instead of today.
- `limit` (query, integer) nullable: Optional maximum entries to return (1 to 25, default 10).

### Responses

- **200** Success
  `application/json` example:
```json
{
 "entries": [
  {
   "tbnr": "137618",
   "text": "Sie missachteten das Rotlicht der Lichtzeichenanlage. Die Rotphase dauerte bereits länger als 1 Sekunde an.",
   "regelsatz_eur": 200,
   "unit": "EUR",
   "points": "2",
   "driving_ban": "1 Monat",
   "probation_category": "A",
   "norms": "§ 37 Abs. 2, § 49 StVO; § 24 Abs. 1, 3 Nr. 5, § 25 StVG; 132.3 BKat; § 4 Abs. 1 BKatV",
   "bkat": "132.3",
   "table": null,
   "qualifier": null,
   "valid_from": "2021-11-09",
   "valid_to": null,
   "attribution": "Quelle: Kraftfahrt-Bundesamt, Bundeseinheitlicher Tatbestandskatalog, 15.1 Auflage",
   "source_url": "https://www.kba.de/DE/Themen/ZentraleRegister/FAER/BT_KAT_OWI/btkat_node.html"
  }
 ],
 "total_returned": 1,
 "has_more": false,
 "as_of": "2026-12-16",
 "filters_applied": {
  "query": "Rotlicht",
  "limit": 10
 },
 "source": {
  "name": "Kraftfahrt-Bundesamt (KBA)",
  "catalogue": "Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI)",
  "edition": "15.1 Auflage",
  "as_of": "2026-10-08",
  "attribution": "Quelle: Kraftfahrt-Bundesamt, Bundeseinheitlicher Tatbestandskatalog, 15.1 Auflage",
  "url": "https://www.kba.de/DE/Themen/ZentraleRegister/FAER/BT_KAT_OWI/btkat_node.html"
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 30
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected tbnr is invalid.",
 "code": "validation_failed",
 "errors": {
  "tbnr": [
   "The selected tbnr is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /reference-values/tatbestandskatalog/{tbnr}

**Read one KBA Tatbestandsnummer (TBNR)**

Retrieve a single entry from the KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI) by
its 6-digit Tatbestandsnummer, valid today or on `as_of`: the single-entry twin of
`lookup_tatbestand`. Free (0 credits). Returns 404 when no entry is valid on the requested date.


### Parameters

- `as_of` (query, string) nullable: Optional YYYY-MM-DD date (not in the future): return entries valid on that date instead of today.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "entry": {
  "tbnr": "137618",
  "text": "Sie missachteten das Rotlicht der Lichtzeichenanlage. Die Rotphase dauerte bereits länger als 1 Sekunde an.",
  "regelsatz_eur": 200,
  "unit": "EUR",
  "points": "2",
  "driving_ban": "1 Monat",
  "probation_category": "A",
  "norms": "§ 37 Abs. 2, § 49 StVO; § 24 Abs. 1, 3 Nr. 5, § 25 StVG; 132.3 BKat; § 4 Abs. 1 BKatV",
  "bkat": "132.3",
  "table": null,
  "qualifier": null,
  "valid_from": "2021-11-09",
  "valid_to": null,
  "attribution": "Quelle: Kraftfahrt-Bundesamt, Bundeseinheitlicher Tatbestandskatalog, 15.1 Auflage",
  "source_url": "https://www.kba.de/DE/Themen/ZentraleRegister/FAER/BT_KAT_OWI/btkat_node.html"
 },
 "as_of": "2026-12-16",
 "source": {
  "name": "Kraftfahrt-Bundesamt (KBA)",
  "catalogue": "Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI)",
  "edition": "15.1 Auflage",
  "as_of": "2026-10-08",
  "attribution": "Quelle: Kraftfahrt-Bundesamt, Bundeseinheitlicher Tatbestandskatalog, 15.1 Auflage",
  "url": "https://www.kba.de/DE/Themen/ZentraleRegister/FAER/BT_KAT_OWI/btkat_node.html"
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 30
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `read` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "read"
}
```
- **404** Not found
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#not_found",
 "title": "Not Found",
 "status": 404,
 "detail": "The requested resource does not exist, or it belongs to another organization.",
 "code": "not_found"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected as_of is invalid.",
 "code": "validation_failed",
 "errors": {
  "as_of": [
   "The selected as_of is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## POST /research-rooms

**Create a research room**

A stored map of the decisions, norms and guidance on one question, showing only the connections you
pass that the citation graph holds, at its own address in the organization's account: the
REST twin of the MCP tool `create_research_room`. Send it first without `confirmed` for a
preview (counts, what was dropped and the price; nothing is stored or charged), then with
`confirmed: true` to store it. Each plan includes a number of rooms per credit period; a room
beyond them costs a fixed number of credits. The same room again is neither stored nor
charged twice.


### Request body

Content-Type: `application/json`

- `question` (string required): The user's question the room answers, in their words (3-500 characters). It is the room's title.
- `name` (string): Optional title the user typed for the room.
- `sources` (array of string): 1-40 sources of the room, decisions, norms and guidance texts, in the order to list them. At least one decision.
- `connections` (array of object): At most 120 connections you found meaningful. Each is checked against the citation graph; one it does not hold is dropped.
- `order` (string): Optional: how the room orders its sources.
- `groups` (array of object): Optional, at most 12: lines of case law.
- `curate` (string): "passed" (default): you pass the connections. "auto": klaracase selects the sources itself, where offered.
- `confirmed` (boolean): false (default): a preview that stores and charges nothing. true: store the room, ONLY after the user said yes to the preview.
- `project_id` (string): Optional workspace project UUID to link this room to.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "status": "preview",
 "organization": {
  "name": "Beispiel Kanzlei"
 },
 "question": "Wann darf der Vermieter wegen Eigenbedarfs kündigen?",
 "name": null,
 "counts": {
  "sources_passed": 3,
  "decisions": 2,
  "norms": 1,
  "guidance": 0,
  "sources_dropped": 0,
  "connections_passed": 3,
  "connections_kept": 2,
  "connections_dropped": 1
 },
 "dropped_connections": [
  {
   "reason": "not_in_graph",
   "count": 1
  }
 ],
 "unknown_sources": [],
 "not_room_sources": [],
 "price": {
  "credits": 0,
  "covered_by_plan": true,
  "already_held": false,
  "sources_included": true,
  "allowance": {
   "included": 3,
   "used": 1,
   "left": 2,
   "period": "credit_period",
   "next_room_credits": 0,
   "price_after": 10
  },
  "says": "Covered by your plan: room 2 of 3 included this credit period. Sources included: opening a decision, norm or guidance text of the room in klaracase costs no further credits."
 },
 "next_step": "Preview for Beispiel Kanzlei. Nothing was stored or charged; confirmation is pending before saving.",
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 0,
  "credits_remaining": 27
 }
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 10 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 10,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `graph` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "graph"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected question is invalid.",
 "code": "validation_failed",
 "errors": {
  "question": [
   "The selected question is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /decisions/search

**Search decisions**

Hybrid search over the German court decisions in the corpus, the REST twin of the MCP tool
`search_decisions`. Phrase the query as German legal concepts. One credit per search, and a
search is its words: paging, and up to 20 combinations of filters and mode on the same words,
cost nothing more this credit period, on REST, MCP or the web app. The `credits` block names
the combinations left in `refinements_left`. A search that finds nothing costs nothing.


### Parameters

- `query` (query, required, string): Search query in German legal-concept phrasing, e.g. "Widerrufsrecht Fernabsatzvertrag Wertersatz Verbraucher". 2-500 characters; longer input is REJECTED.
- `court` (query, string) nullable: Court filter on the indexed court name: the court, not the chamber, e.g. "BGH" or "OLG Hamm" (values: corpus_coverage(facet_field="court_name")).
- `branch` (query, string enum[ordentlich, verwaltung, sozial, arbeit, finanz, verfassung, patent, unbekannt]) nullable: Gerichtsbarkeit (court branch) filter, e.g. "arbeit". It names the COURT JURISDICTION that decided the case, not the legal subject area. "patent" covers the Bundespatentgericht and the EPO Boards of Appeal: BGH patent decisions sit under "ordentlich".
- `spruchkoerper` (query, string) nullable: Chamber or senate filter (Spruchkörper), e.g. "VIII. Zivilsenat" or "2. Senat".
- `area` (query, string) nullable: Legal subject area filter (Rechtsgebiet), e.g. "Mietrecht" or "Arbeitsrecht".
- `sort` (query, string enum[relevance, most_cited]) nullable: Result ordering: "relevance" (default) or "most_cited" (by inbound corpus citations, then prominence and date).
- `document_type` (query, string enum[Urteil, Beschluss, Verfügung, Sonstige, Gerichtsbescheid, Schlussanträge]) nullable: One decision document type, e.g. "Urteil".
- `cited_norm` (query, string) nullable: Decisions whose extracted Normenkette cites this statute, e.g. "§ 906 BGB". One §-token; subdivisions nest ("§ 823 BGB" matches "§ 823 Abs. 1 BGB").
- `cited_statutes` (query, array of string enum[StGB, StPO, InsO, DSGVO, GDPR, BDSG, BauGB, BBauG, BauNVO, StVG, StVO, FeV, StVZO, FZV, PflVG, BKatV, KfzPflVV]): Any section of these statutes, e.g. ["StGB", "StPO"]. One of: StGB, StPO, InsO, DSGVO, GDPR, BDSG, BauGB, BBauG, BauNVO, StVG, StVO, FeV, StVZO, FZV, PflVG, BKatV, KfzPflVV.
- `date_from` (query, string) nullable: Earliest decision date, inclusive, YYYY-MM-DD, e.g. "2015-01-01". ACCURACY CAVEAT: a scanned decision can carry a WRONG stored date; see `date_source`/`date_confidence`.
- `date_to` (query, string) nullable: Latest decision date, inclusive, YYYY-MM-DD, e.g. "2020-12-31", not earlier than date_from. ACCURACY CAVEAT: a scanned decision can carry a WRONG stored date; see `date_source`/`date_confidence`.
- `mode` (query, string enum[keyword, semantic, hybrid]) nullable: Search mode. "hybrid" (default) matches by meaning and by words. "keyword" requires ALL query terms at once and matches a citation query ("§ 550a BGB", "VIII ZR 311/02") EXACTLY, with no typo tolerance. "semantic" matches by meaning only. Unset does not guarantee hybrid: a precise identifier is auto-classified to keyword.
- `limit` (query, integer) nullable: Maximum results, e.g. 10. Default 20, also the hard cap.
- `page` (query, integer) nullable: 1-based page number, e.g. 2 (default 1, maximum 10), for results past the first page when `candidate_pool` exceeds `limit`.
- `bridge` (query, boolean) nullable: Whether the server may ADD related German legal terms to your query: true (default) or false. `query_expansion` lists what was added.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "results": [
  {
   "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "aktenzeichen": "1 StR 185/01",
   "court": "BGH",
   "date": "2001-11-15",
   "document_type": "Urteil",
   "title": "BGH, Urteil vom 15.11.2001",
   "snippet": "… die <mark>Vermögensbetreuungspflicht</mark> des Geschäftsführers …",
   "snippets": [
    {
     "text": "… die <mark>Vermögensbetreuungspflicht</mark> des Geschäftsführers …",
     "rn": 21
    }
   ],
   "chunk_title": "Gründe",
   "rn_range": "21-23",
   "fundstelle": "BGH, Urt. v. 15.11.2001 – 1 StR 185/01",
   "fortgeltung_checked": false,
   "fortgeltung_note": "Rechtskraft/Fortgeltung (whether a decision is still good law) is NOT checked. A decision returned here may have been quashed or superseded on appeal, and the ABSENCE of any such note is not evidence that it still stands.",
   "corpus_url": "https://klaracase.de/decisions/0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
   "source_url": "https://www.rechtsprechung-im-internet.de/jportal/?quelle=jlink&docid=KORE300542001&psml=bsjrsprod.psml&max=true",
   "confidence": "high"
  }
 ],
 "payload_truncated": false,
 "total_available": {
  "value": 42,
  "is_floor": false
 },
 "total_available_basis": "matching_indexed_passages_lexical_arm",
 "candidate_pool": 42,
 "pool_exhaustive": false,
 "truncated": true,
 "page": 1,
 "limit": 20,
 "mode": "hybrid",
 "frequently_cited_by_results": [],
 "query_expansion": {
  "status": "abstained",
  "applied": false,
  "reason": "no_lay_term",
  "note": "Nothing was added to your query: it was retrieved exactly as you typed it. …"
 },
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 1,
  "credits_remaining": 29
 },
 "top_confidence": "high"
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 1 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 1,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `search` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "search"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected query is invalid.",
 "code": "validation_failed",
 "errors": {
  "query": [
   "The selected query is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## GET /search

**Search statutes and decisions**

One search over German statutes and court decisions, answered in two sections, the REST twin
of the MCP tool `cross_type_search`. One credit per search, and a search is its words: the
same words on `GET /api/v1/decisions/search`, MCP or the web app, and up to 20 combinations of
filters and mode on them, cost nothing more this credit period. A search that finds nothing
costs nothing. A search that is only a law's abbreviation, such as `BGB`, lists that law first,
from its opening, and the answer names the law it read in `law_query` (`read_as`, `law_id`);
the key is absent on every other answer.


### Parameters

- `query` (query, required, string): Search query, German legal-concept phrasing, e.g. "Widerrufsrecht Fernabsatzvertrag Wertersatz Verbraucher". 2-500 characters; longer input is REJECTED, not truncated.
- `jurisdiction` (query, string) nullable: Jurisdiction code: narrows the LAWS section only (`DE`, `EU` law and Treaties, `XI` international); counts via corpus_coverage(facet_field="jurisdiction").
- `court` (query, string) nullable: Court, canonical German short form, e.g. "BGH".
- `branch` (query, string enum[ordentlich, verwaltung, sozial, arbeit, finanz, verfassung, patent, unbekannt]) nullable: Gerichtsbarkeit: the COURT JURISDICTION that decided the case, not the legal subject area. "patent" covers the Bundespatentgericht and the EPO Boards of Appeal; BGH patent decisions sit under "ordentlich".
- `date_from` (query, string) nullable: Earliest decision date, inclusive, YYYY-MM-DD, e.g. "2015-01-01". Decisions section only.
- `date_to` (query, string) nullable: Latest decision date, inclusive, YYYY-MM-DD, e.g. "2020-12-31", NOT earlier than date_from.
- `mode` (query, string enum[keyword, semantic, hybrid]) nullable: hybrid (default) matches by meaning and words, keyword requires every query term, semantic matches by meaning only.
- `document_type` (query, string enum[Urteil, Beschluss, Verfügung, Sonstige, Gerichtsbescheid, Schlussanträge]) nullable: One decision document type, e.g. "Urteil".
- `cited_norm` (query, string) nullable: Decisions whose EXTRACTED Normenkette cites this statute, e.g. "§ 906 BGB". Canonicalized; subdivisions nest.
- `cited_statutes` (query, array of string enum[StGB, StPO, InsO, DSGVO, GDPR, BDSG, BauGB, BBauG, BauNVO, StVG, StVO, FeV, StVZO, FZV, PflVG, BKatV, KfzPflVV]): Any section of these statutes, one of: StGB, StPO, InsO, DSGVO, GDPR, BDSG, BauGB, BBauG, BauNVO, StVG, StVO, FeV, StVZO, FZV, PflVG, BKatV, KfzPflVV.
- `limit` (query, integer) nullable: Rows PER section (default 5, capped at 10).
- `bridge` (query, boolean) nullable: Whether the server may ADD terms to your query, `query_expansion` included: true (default) or false, which searches your literal query and adds nothing.
- `types` (query, array of string enum[laws, decisions, guidance]): Sections to search, e.g. ["guidance"]; default all three.

### Responses

- **200** Success
  `application/json` example:
```json
{
 "sections": {
  "laws": [
   {
    "id": "0193b0c4-8c4f-7e60-ab32-4d5e6f7a8b92",
    "artifact_type": "LAW",
    "aktenzeichen": null,
    "court": null,
    "date": null,
    "document_type": null,
    "title": "§ 266 StGB Untreue",
    "snippet": "… <mark>Vermögensbetreuungspflicht</mark> …",
    "snippets": [
     {
      "text": "… <mark>Vermögensbetreuungspflicht</mark> …"
     }
    ],
    "chunk_title": null,
    "rn_range": null,
    "fundstelle": "§ 266 StGB Untreue",
    "breadcrumb": null,
    "abbreviation": "StGB",
    "law_type": "Gesetz",
    "jurisdiction": "DE",
    "corpus_url": "https://klaracase.de/laws/0193b0c4-8c4f-7e60-ab32-4d5e6f7a8b92",
    "confidence": "high"
   }
  ],
  "decisions": [
   {
    "id": "0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
    "artifact_type": "DECISION",
    "aktenzeichen": "1 StR 185/01",
    "court": "BGH",
    "date": "2001-11-15",
    "document_type": "Urteil",
    "title": "BGH, Urteil vom 15.11.2001",
    "snippet": "… <mark>Vermögensbetreuungspflicht</mark> …",
    "snippets": [
     {
      "text": "… <mark>Vermögensbetreuungspflicht</mark> …",
      "rn": 21
     }
    ],
    "chunk_title": "Gründe",
    "rn_range": "21-23",
    "fundstelle": "BGH, Urt. v. 15.11.2001 – 1 StR 185/01",
    "fortgeltung_checked": false,
    "fortgeltung_note": "Rechtskraft/Fortgeltung (whether a decision is still good law) is NOT checked. A decision returned here may have been quashed or superseded on appeal, and the ABSENCE of any such note is not evidence that it still stands.",
    "corpus_url": "https://klaracase.de/decisions/0193b0c4-5f1e-7a2b-9c3d-4e5f6a7b8c9d",
    "source_url": "https://www.rechtsprechung-im-internet.de/jportal/?quelle=jlink&docid=KORE300542001&psml=bsjrsprod.psml&max=true",
    "confidence": "medium"
   }
  ]
 },
 "section_totals": {
  "laws": {
   "total_available": {
    "value": 3,
    "is_floor": false
   },
   "total_available_basis": "matching_indexed_passages_lexical_arm",
   "candidate_pool": 3,
   "pool_exhaustive": true,
   "truncated": false
  },
  "decisions": {
   "total_available": {
    "value": 7,
    "is_floor": false
   },
   "total_available_basis": "matching_indexed_passages_lexical_arm",
   "candidate_pool": 7,
   "pool_exhaustive": true,
   "truncated": true
  }
 },
 "limit": 5,
 "total_available": {
  "value": 10,
  "is_floor": false
 },
 "total_available_basis": "matching_indexed_passages_lexical_arm",
 "pool_exhaustive": true,
 "truncated": true,
 "mode": "hybrid",
 "query_expansion": {
  "status": "abstained",
  "applied": false,
  "reason": "no_lay_term",
  "note": "Nothing was added to your query: it was retrieved exactly as you typed it. …"
 },
 "frequently_cited_by_results": [],
 "norms_cited_by_decision_results": [],
 "api_version": "0.126.0",
 "changelog_url": "https://klaracase.de/docs/mcp/changelog",
 "credits": {
  "metered": true,
  "cost": 1,
  "credits_remaining": 28
 },
 "top_confidence": "high"
}
```
- **401** Unauthenticated
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#unauthenticated",
 "title": "Unauthorized",
 "status": 401,
 "detail": "Authentication is required. Send a Klaracase API token as a Bearer token.",
 "code": "unauthenticated"
}
```
- **402** Out of credits
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#insufficient_credits",
 "title": "Payment Required",
 "status": 402,
 "detail": "Insufficient credits: this call costs 1 credit(s), but organization \"Kanzlei Beispiel\" has 0 remaining in the current period. The plan credits for this billing period are used up. An organization admin can change the plan at https://klaracase.de/org/billing/plans. For questions about credits, write to us through https://klaracase.de/support. Credits renew automatically at the start of the next credit period, which is the next calendar month (UTC) on a free plan.",
 "code": "insufficient_credits",
 "cost": 1,
 "balance": 0
}
```
- **403** Forbidden
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_ability_missing",
 "title": "Forbidden",
 "status": 403,
 "detail": "This API token does not carry the `search` ability this endpoint needs. Nothing was executed and nothing was charged. Create a token with that ability in Settings, API tokens.",
 "code": "token_ability_missing",
 "required_ability": "search"
}
```
- **409** Conflict
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#token_org_missing",
 "title": "Conflict",
 "status": 409,
 "detail": "This API token was created before tokens named an organization, so the API cannot tell which organization it acts for. Create a new token in Settings, API tokens; it acts for the organization you have open.",
 "code": "token_org_missing"
}
```
- **422** Validation error
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#validation_failed",
 "title": "Unprocessable Content",
 "status": 422,
 "detail": "The selected query is invalid.",
 "code": "validation_failed",
 "errors": {
  "query": [
   "The selected query is invalid."
  ]
 }
}
```
- **429** Too many requests
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#rate_limited",
 "title": "Too Many Requests",
 "status": 429,
 "detail": "Too many requests for this token. Wait `retry_after_seconds` and retry. Nothing was executed and nothing was charged.",
 "code": "rate_limited",
 "retry_after_seconds": 42
}
```
- **503** Service unavailable
  `application/problem+json` example:
```json
{
 "type": "https://klaracase.de/docs/api/errors#backend_unavailable",
 "title": "Service Unavailable",
 "status": 503,
 "detail": "The backend could not complete this call, so nothing was charged. Retry in a few seconds.",
 "code": "backend_unavailable"
}
```

## Components
```json
{
 "securitySchemes": {
  "default": {
   "type": "http",
   "scheme": "bearer",
   "description": "Send an API token as `Authorization: Bearer <token>`. Create the token in Settings, API tokens: it acts for the organization you have open when you create it, carries the abilities you select, and expires after 365 days unless you choose a shorter lifetime. A browser session is not accepted."
  }
 },
 "schemas": {
  "Problem": {
   "type": "object",
   "description": "An RFC 9457 problem, served as application/problem+json. `code` is stable and machine-readable; `detail` is prose for a human and may change.",
   "required": [
    "type",
    "title",
    "status",
    "detail",
    "code"
   ],
   "properties": {
    "type": {
     "type": "string",
     "format": "uri",
     "description": "A URI naming the problem: https://klaracase.de/docs/api/errors#<code>."
    },
    "title": {
     "type": "string",
     "description": "The HTTP status text."
    },
    "status": {
     "type": "integer",
     "description": "The HTTP status code."
    },
    "detail": {
     "type": "string",
     "description": "What went wrong and what to do, for a human."
    },
    "code": {
     "type": "string",
     "description": "The machine-readable reason, the same vocabulary the MCP tools serve as `error_code`, e.g. `insufficient_credits`, `token_limit_reached`, `token_ability_missing`, `two_factor_required`, `validation_failed`, `rate_limited`, `volume_cap`, `not_found`, `backend_unavailable`."
    },
    "cost": {
     "type": "integer",
     "description": "On 402 `insufficient_credits`: what the call would have cost, in credits."
    },
    "balance": {
     "type": "integer",
     "description": "On 402 `insufficient_credits`: the organization's remaining plan credits this period."
    },
    "reason": {
     "type": "string",
     "enum": [
      "api_budget_empty",
      "api_budget_not_available"
     ],
     "description": "On 402 `insufficient_credits`, only while the prepaid API budget is available: why the call could not be paid. `api_budget_empty`: the organization may load an API budget and what it holds does not cover this call. `api_budget_not_available`: the organization has no API budget to draw on, or its budget is on hold, and topping up is not possible from its plan. `plan_credits_exhausted` is reserved for a refusal where the API budget plays no part and is not served on this API today. A client must tolerate a value it does not know and treat it like `api_budget_not_available`. Nothing ran and nothing was charged in either case."
    },
    "top_up_url": {
     "type": "string",
     "format": "uri",
     "description": "On 402 `insufficient_credits`: the page where an organization admin loads the API budget. Present only when the organization may load one. It is for a human admin: a program or an AI agent must not open it or follow it, only show it to its user."
    },
    "api_budget": {
     "allOf": [
      {
       "$ref": "#/components/schemas/ApiBudget"
      }
     ],
     "description": "On 402 `insufficient_credits`, only while the prepaid API budget is available and the organization holds a budget or may load one: the API budget as it stands, the same object as `credits.api_budget` on an answer. Nothing was taken from it. The key is absent otherwise, never null."
    },
    "required_ability": {
     "type": "string",
     "description": "On 403 `token_ability_missing`: the token ability the endpoint needs."
    },
    "errors": {
     "type": "object",
     "description": "On 422 `validation_failed`: the messages per argument.",
     "additionalProperties": {
      "type": "array",
      "items": {
       "type": "string"
      }
     }
    },
    "retry_after_seconds": {
     "type": "integer",
     "description": "On 429: how long to wait before retrying. Also sent as the Retry-After header."
    },
    "unit": {
     "type": "string",
     "description": "On 429 `volume_cap`: the capped unit, `rows` or `documents`. On 402 `token_limit_reached`: always `credits`."
    },
    "cap": {
     "type": "integer",
     "description": "On 429 `volume_cap`: the organization's daily cap for that unit. On 402 `token_limit_reached`: the credit limit of this API key for the period."
    },
    "spent": {
     "type": "integer",
     "description": "On 402 `token_limit_reached`: the credits this API key has used in the period, plan credits and API budget together."
    },
    "resets_at": {
     "type": "string",
     "format": "date-time",
     "description": "On 429 `volume_cap`: when the daily cap resets (midnight Europe/Berlin). On 402 `token_limit_reached`: when the credit period of the key ends and its count starts again."
    },
    "settings_url": {
     "type": "string",
     "format": "uri",
     "description": "On 402 `token_limit_reached`: the page where an organization admin changes the limit of the key. It is for a human admin: a program or an AI agent must not open it."
    },
    "next_step": {
     "type": "object",
     "description": "Optional. On a refusal for an id or citation that names nothing we can serve (`not_found` and `ids_unresolved`, and the unparseable-reference refusals of the norm and guidance reads): the one call that may find what was asked for. `tool` is the name of the MCP tool that makes the same call as `url`, as an MCP client calls it (not a REST path). `arguments` is the input of that call. `url` is the REST call: a GET path under `/api/v1` that you call with the same bearer token, which needs the `search` ability. Following `url` is a normal search call and is charged like one. For a decision id that names a court and a day, `arguments` and `url` carry that day as `date_from` and `date_to`. A step is only named where a valid call exists; the member is absent otherwise, never null.",
     "required": [
      "tool",
      "arguments"
     ],
     "properties": {
      "tool": {
       "type": "string",
       "description": "The MCP tool that makes the same call as `url`: `search_decisions` or `cross_type_search`."
      },
      "arguments": {
       "type": "object",
       "description": "The input of that call: the same keys as the query of `url`.",
       "additionalProperties": true
      },
      "url": {
       "type": "string",
       "description": "The REST path of the same call, relative to the host, for example `/api/v1/decisions/search?query=VIII%20ZR%20999%2F99`."
      }
     }
    },
    "candidates": {
     "type": "array",
     "description": "Optional. On a refusal that holds documents the request may mean (`ambiguous_aktenzeichen`, `not_found_under_filter`, `guidance_ambiguous`, `guidance_underspecified` of a letter named by issuer and date alone, `ambiguous`, a `not_found` of the citation graph that a `court` or `date` filter caused, and a decision `not_found` whose id names decisions we hold when read another way): each is a document we hold, never the requested one. Each carries `match_basis`, the rule that listed it. On a decision `not_found` it is one of `court_prefix` (a court and a file number), `docket_variant` (another spelling of the file number), `bverfge_fundstelle`, `reporter_fundstelle` (a Fundstelle) or `court_and_date` (a court and a day); on a letter it is `issuer_and_date`. Read one with its `id` in a second call. At most 10 are listed, with `candidates_truncated: true` when more matched.",
     "items": {
      "type": "object",
      "additionalProperties": true
     }
    },
    "candidates_truncated": {
     "type": "boolean",
     "description": "Optional. Present, and `true`, only when `candidates` was cut at 10."
    },
    "candidates_complete": {
     "type": "boolean",
     "description": "Optional. Present, and `false`, when `candidates` lists what we hold for an issuer and a day or for a court and a day, not every document of that day (`match_basis` `issuer_and_date` or `court_and_date`). Never `true`."
    },
    "unresolved": {
     "type": "array",
     "description": "Optional. On 422 `ids_unresolved` of a datapackage: one item for each id that did not resolve, in the order sent. Each item includes a `reason` (`not_found`, `ambiguous` or `quarantined`). For an ambiguous id, or a `not_found` id that names decisions we hold when read another way, it includes its `candidates` with `match_basis`. The list is held inside the response budget: `unresolved_truncated: true` says it was cut.",
     "items": {
      "type": "object",
      "additionalProperties": true
     }
    },
    "unresolved_truncated": {
     "type": "boolean",
     "description": "Optional. Present, and `true`, only when `unresolved` was cut to fit the response budget."
    }
   }
  },
  "Credits": {
   "type": "object",
   "description": "What this call cost and what is left. `metered` is false, with null numbers, for a caller who is never charged. Plan credits are spent first. While the prepaid API budget is available, a call the plan credits do not cover is paid from the API budget, in whole, never in part.",
   "required": [
    "metered",
    "cost",
    "credits_remaining"
   ],
   "properties": {
    "metered": {
     "type": "boolean",
     "description": "Whether this call was charged against an organization."
    },
    "cost": {
     "type": "integer",
     "nullable": true,
     "description": "The credits this call took, plan credits and API budget together; 0 for a repeat the API deduplicated. Null when `metered` is false."
    },
    "credits_remaining": {
     "type": "integer",
     "nullable": true,
     "description": "The plan credits left in the current credit period after this call. It never counts the API budget. Null when `metered` is false."
    },
    "included": {
     "type": "boolean",
     "description": "Optional, on a metered call. True when the answer was already paid for in the organization's credit period, by a repeat of the same call or by a larger purchase that included it, so this call took no credits. The key is absent for a caller who is never charged."
    },
    "covered_by": {
     "type": "string",
     "nullable": true,
     "description": "Optional, on a metered call. The operation (for example `document.unlock`) whose charge made this call free. Null unless `included` is true. It never names who paid, on which surface or when. The key is absent for a caller who is never charged."
    },
    "refinements_left": {
     "type": "integer",
     "minimum": 0,
     "description": "Optional, on a search only. A search is its words: changing the filters, the sort or the mode on the same words is included up to 20 distinct combinations per credit period, and paging never counts. This is how many of them this search still includes. The key is absent on every other operation and for a caller who is never charged."
    },
    "api_budget": {
     "allOf": [
      {
       "$ref": "#/components/schemas/ApiBudget"
      }
     ],
     "description": "Optional. Present only while the prepaid API budget is available and the organization holds a budget or may load one. The key is absent otherwise, never null."
    }
   }
  },
  "ApiBudget": {
   "type": "object",
   "description": "The prepaid API budget of the organization after this call. It pays for API and MCP calls once the plan credits are used up, and it does not expire. The web app never draws on it.",
   "required": [
    "cents",
    "rate_cents_per_credit",
    "credits_at_rate"
   ],
   "properties": {
    "cents": {
     "type": "integer",
     "description": "The budget after this call, in euro cents. It can be negative after a payment was lost."
    },
    "rate_cents_per_credit": {
     "type": "integer",
     "minimum": 1,
     "description": "What one credit costs from the budget, in whole euro cents. This is the rate for the organization, which a contract can set apart from the list rate."
    },
    "credits_at_rate": {
     "type": "integer",
     "minimum": 0,
     "description": "How many further credits the spendable part of the budget pays for at that rate. 0 when the budget is empty or on hold."
    }
   }
  },
  "TreatyNorm": {
   "type": "object",
   "description": "Present only when the served norm belongs to an interstate treaty (Staatsvertrag). Discloses the edition, participating Länder, served Land copy, unofficial-reading caveat and any wording or pending-amendment notes. Absent on federal and EU norms.",
   "required": [
    "key",
    "version_key",
    "work",
    "edition",
    "edition_selected_by",
    "date_used",
    "version",
    "other_editions",
    "served_copy",
    "reading",
    "reading_notice",
    "implementing_laws_note",
    "wording_uncertain",
    "wording_note",
    "provision_note"
   ],
   "properties": {
    "key": {
     "type": "string",
     "description": "Stable provision key within the edition (work/edition/provision, e.g. `glustv/2021/§4`)."
    },
    "version_key": {
     "type": "string",
     "description": "Stable version key including the served slice start date (e.g. `glustv/2021/§4/2021-07-01`)."
    },
    "work": {
     "type": "object",
     "required": [
      "key",
      "title",
      "abbreviation"
     ],
     "properties": {
      "key": {
       "type": "string",
       "description": "Machine identifier of the treaty work."
      },
      "title": {
       "type": "string",
       "description": "Title of the treaty work."
      },
      "abbreviation": {
       "type": "string",
       "description": "Common abbreviation of the treaty work."
      }
     }
    },
    "edition": {
     "type": "object",
     "required": [
      "key",
      "label",
      "official_title",
      "instrument",
      "in_force_from",
      "in_force_until",
      "lifecycle",
      "stand",
      "related_instruments",
      "lands"
     ],
     "properties": {
      "key": {
       "type": "string",
       "description": "Edition identifier (e.g. `2021`)."
      },
      "label": {
       "type": "string",
       "description": "Edition citation label (e.g. `GlüStV 2021`)."
      },
      "official_title": {
       "type": "string",
       "description": "Official title of this edition."
      },
      "instrument": {
       "type": "object",
       "required": [
        "title",
        "signed_on",
        "signed_note",
        "gazette_reference",
        "gazette_note"
       ],
       "properties": {
        "title": {
         "type": "string",
         "description": "Title of the publishing treaty or amending treaty."
        },
        "signed_on": {
         "type": "string",
         "format": "date",
         "nullable": true,
         "description": "Signing date (YYYY-MM-DD), or null where signing dates vary across Länder."
        },
        "signed_note": {
         "type": "string",
         "nullable": true,
         "description": "Additional signing context when no single signing date applies."
        },
        "gazette_reference": {
         "type": "string",
         "nullable": true,
         "description": "Single gazette reference if applicable, or null when published per Land."
        },
        "gazette_note": {
         "type": "string",
         "nullable": true,
         "description": "Note on gazette publication."
        }
       }
      },
      "in_force_from": {
       "type": "string",
       "format": "date",
       "description": "Edition in-force start date (YYYY-MM-DD)."
      },
      "in_force_until": {
       "type": "string",
       "format": "date",
       "nullable": true,
       "description": "Edition in-force end date (YYYY-MM-DD), or null while in force."
      },
      "lifecycle": {
       "type": "string",
       "enum": [
        "current",
        "superseded",
        "repealed"
       ],
       "description": "Edition lifecycle as of the call date."
      },
      "stand": {
       "type": "object",
       "nullable": true,
       "description": "Latest amending treaty reflected in this edition.",
       "properties": {
        "instrument": {
         "type": "string",
         "description": "Name of the amending treaty."
        },
        "in_force_from": {
         "type": "string",
         "format": "date",
         "nullable": true,
         "description": "Effective date of the amending treaty."
        }
       }
      },
      "related_instruments": {
       "type": "array",
       "description": "Amending treaties associated with this edition.",
       "items": {
        "type": "object",
        "additionalProperties": true
       }
      },
      "lands": {
       "type": "array",
       "description": "Participating Länder with their individual in-force dates, approval laws and gazette citations.",
       "items": {
        "type": "object",
        "required": [
         "state_code",
         "in_force_from",
         "approval",
         "gazette_reference",
         "notice",
         "status"
        ],
        "properties": {
         "state_code": {
          "type": "string",
          "description": "Two-letter ISO Land code (e.g. `SH`, `BY`)."
         },
         "in_force_from": {
          "type": "string",
          "format": "date",
          "nullable": true,
          "description": "In-force date for this Land."
         },
         "approval": {
          "type": "string",
          "nullable": true,
          "description": "Land approval law or parliamentary consent."
         },
         "gazette_reference": {
          "type": "string",
          "nullable": true,
          "description": "Official Land gazette citation."
         },
         "notice": {
          "type": "string",
          "nullable": true,
          "description": "Entry-into-force notice in the Land gazette."
         },
         "status": {
          "type": "string",
          "nullable": true,
          "description": "Source verification status for this Land entry (`official`, `lead`, `not_found`)."
         }
        }
       }
      }
     }
    },
    "edition_selected_by": {
     "type": "string",
     "enum": [
      "citation",
      "date",
      "only_edition_holding_provision"
     ],
     "description": "How the edition was chosen: named in the citation (`citation`), active on `date_used` (`date`), or the newest edition holding a provision absent from the current edition (`only_edition_holding_provision`)."
    },
    "date_used": {
     "type": "string",
     "format": "date",
     "description": "The date (YYYY-MM-DD) used to choose the edition and text version."
    },
    "version": {
     "type": "object",
     "required": [
      "from",
      "until"
     ],
     "properties": {
      "from": {
       "type": "string",
       "format": "date",
       "description": "Start date of the served treaty version slice."
      },
      "until": {
       "type": "string",
       "format": "date",
       "nullable": true,
       "description": "End date of the served treaty version slice, or null while open-ended."
      }
     }
    },
    "other_editions": {
     "type": "array",
     "description": "Other editions of the same treaty work with their in-force period, lifecycle and whether they hold this provision.",
     "items": {
      "type": "object",
      "required": [
       "edition",
       "label",
       "in_force_from",
       "in_force_until",
       "lifecycle",
       "holds_provision"
      ],
      "properties": {
       "edition": {
        "type": "string"
       },
       "label": {
        "type": "string"
       },
       "in_force_from": {
        "type": "string",
        "format": "date"
       },
       "in_force_until": {
        "type": "string",
        "format": "date",
        "nullable": true
       },
       "lifecycle": {
        "type": "string",
        "enum": [
         "current",
         "superseded",
         "repealed"
        ]
       },
       "holds_provision": {
        "type": "boolean"
       }
      }
     }
    },
    "served_copy": {
     "type": "object",
     "required": [
      "state_code",
      "pinned_as",
      "source_url",
      "retrieved_at",
      "valid_from",
      "valid_to"
     ],
     "description": "The Land portal copy from which the served text was read.",
     "properties": {
      "state_code": {
       "type": "string",
       "nullable": true,
       "description": "Two-letter code of the Land whose portal copy was served."
      },
      "pinned_as": {
       "type": "string",
       "enum": [
        "reference_land",
        "provision_exception"
       ],
       "description": "Whether this Land is the edition default (`reference_land`) or a per-provision override (`provision_exception`)."
      },
      "source_url": {
       "type": "string",
       "format": "uri",
       "nullable": true,
       "description": "Official Land portal page for the served copy, or null if not recorded."
      },
      "retrieved_at": {
       "type": "string",
       "format": "date",
       "nullable": true,
       "description": "Date the served Land copy was retrieved (YYYY-MM-DD)."
      },
      "valid_from": {
       "type": "string",
       "format": "date",
       "nullable": true,
       "description": "Validity start stated on the Land portal copy."
      },
      "valid_to": {
       "type": "string",
       "format": "date",
       "nullable": true,
       "description": "Validity end stated on the Land portal copy, or null."
      }
     }
    },
    "reading": {
     "type": "string",
     "enum": [
      "unofficial_consolidated_reading"
     ],
     "description": "Machine token stating the reading status of the text."
    },
    "reading_notice": {
     "type": "string",
     "description": "Human-readable caveat that this is an unofficial consolidated reading from one Land copy and each Land gazette is authoritative."
    },
    "implementing_laws_note": {
     "type": "string",
     "nullable": true,
     "description": "Note that Land implementing laws (Ausführungsgesetze) are separate state law and not included here."
    },
    "wording_uncertain": {
     "type": "boolean",
     "description": "True when an unresolved substantive wording difference across Land copies is open on this provision."
    },
    "wording_note": {
     "type": "string",
     "nullable": true,
     "description": "Details of any open wording difference when `wording_uncertain` is true."
    },
    "provision_note": {
     "type": "string",
     "nullable": true,
     "description": "Provision-specific caveat (for example, a signed amending treaty whose in-force date is pending)."
    }
   }
  }
 }
}
```