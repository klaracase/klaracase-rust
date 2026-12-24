//! The short forms of a call: one-argument reads, request builders, paging, waiting, files.

mod common;

use std::sync::Arc;
use std::time::Duration;

use klaracase::{
    Branch, CoverageParams, CreateCitationCheckParams, CreateResearchRoomParams, DecisionSort,
    DocumentStatus, Error, FacetField, FacetType, FacetsParams, GetDecisionParams,
    GetGuidanceParams, GetNormParams, Klaracase, Lifecycle, Open, ResearchRoomConnection,
    SearchDecisionsParams, SearchType, Statute, TatbestandskatalogGetParams,
    TatbestandskatalogSearchParams, UploadParams,
};
use serde_json::{Value, json};

use common::{FakeTime, MockResponse, MockServer};

const SEARCH_BODY: &str = include_str!("fixtures/examples/decisions.search.json");
const CITATIONS_BODY: &str = include_str!("fixtures/examples/decisions.citations.json");
const DECISION_BODY: &str = include_str!("fixtures/examples/decisions.show.json");
const NORM_BODY: &str = include_str!("fixtures/examples/norms.show.json");
const NORM_TREATY_BODY: &str = include_str!("fixtures/examples/norms.show.treaty.json");
const COVERAGE_BODY: &str = include_str!("fixtures/examples/corpus.coverage.json");
const TATBESTAND_SEARCH_BODY: &str =
    include_str!("fixtures/examples/reference-values.tatbestandskatalog.json");
const TATBESTAND_SHOW_BODY: &str =
    include_str!("fixtures/examples/reference-values.tatbestandskatalog.show.json");
const CHECK_BODY: &str = include_str!("fixtures/examples/citation-checks.show.json");
const UPLOADED: &str = include_str!("fixtures/conformance/bodies/documents.uploaded.json");
const EXTRACTING: &str = include_str!("fixtures/conformance/bodies/documents.extracting.json");
const READY: &str = include_str!("fixtures/conformance/bodies/documents.ready.json");
const GUIDANCE_BODY: &str = include_str!("fixtures/examples/guidance.show.json");
const ROOM_BODY: &str = include_str!("fixtures/examples/research-rooms.store.json");
const SEARCH_CROSS_BODY: &str = include_str!("fixtures/examples/search.json");
const FACETS_BODY: &str = include_str!("fixtures/examples/corpus.facets.json");
const FAILED: &str =
    include_str!("fixtures/conformance/bodies/documents.failed.encrypted_pdf.json");

fn client_for(server: &MockServer, time: &FakeTime) -> Klaracase {
    Klaracase::builder()
        .token("klc_your_token_here")
        .base_url(server.base_url())
        .sleeper(Arc::new(time.clone()))
        .clock(Arc::new(time.clone()))
        .build()
        .expect("client")
}

fn plain_client(server: &MockServer) -> Klaracase {
    client_for(server, &FakeTime::new())
}

/// The search example with a different `results` list.
fn search_page(results: usize) -> String {
    let mut body: Value = serde_json::from_str(SEARCH_BODY).unwrap();
    let row = body["results"][0].clone();
    body["results"] = Value::Array(vec![row; results]);
    body.to_string()
}

fn pages_asked(server: &MockServer) -> Vec<String> {
    server
        .requests()
        .iter()
        .map(|request| {
            request
                .query_pairs()
                .into_iter()
                .find(|(name, _)| name == "page")
                .map_or_else(|| "-".to_owned(), |(_, value)| value)
        })
        .collect()
}

#[tokio::test]
async fn the_search_builder_sends_what_search_with_sends() {
    let server = MockServer::start(vec![MockResponse::json(200, SEARCH_BODY)], true).await;
    let client = plain_client(&server);

    client
        .decisions()
        .search("Untreue")
        .court("BGH")
        .branch(Branch::Ordentlich)
        .limit(5)
        .send()
        .await
        .expect("builder");
    client
        .decisions()
        .search_with(
            SearchDecisionsParams::new("Untreue")
                .court("BGH")
                .branch(Branch::Ordentlich)
                .limit(5),
        )
        .await
        .expect("params");

    let requests = server.requests();
    assert_eq!(requests[0].query_pairs(), requests[1].query_pairs());
    assert_eq!(requests[0].path, "/api/v1/decisions/search");
}

#[tokio::test]
async fn one_argument_reads_send_no_query_and_get_with_sends_the_slice() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, DECISION_BODY),
            MockResponse::json(200, DECISION_BODY),
            MockResponse::json(200, NORM_BODY),
        ],
        true,
    )
    .await;
    let client = plain_client(&server);

    client.decisions().get("1 StR 185/01").await.expect("get");
    client
        .decisions()
        .get_with(
            "1 StR 185/01",
            klaracase::GetDecisionParams::default().max_chars(4000),
        )
        .await
        .expect("get_with");
    client.norms().get("§ 535 BGB").await.expect("norm");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/decisions/1%20StR%20185%2F01");
    assert_eq!(requests[0].raw_query, None);
    assert_eq!(
        requests[1].query_pairs(),
        [("max_chars".to_owned(), "4000".to_owned())]
    );
    assert_eq!(requests[2].path, "/api/v1/norms/%C2%A7%20535%20BGB");
}

#[tokio::test]
async fn a_pager_stops_at_the_first_empty_page_and_does_not_return_it() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, &search_page(2)),
            MockResponse::json(200, &search_page(1)),
            MockResponse::json(200, &search_page(0)),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let mut pager = client.decisions().search("Untreue").limit(2).pages(5);
    let mut sizes = Vec::new();
    while let Some(page) = pager.next_page().await.expect("page") {
        sizes.push(page.results.len());
        assert_eq!(page.meta.status, 200);
    }

    assert_eq!(sizes, [2, 1]);
    assert_eq!(pages_asked(&server), ["1", "2", "3"]);
    assert_eq!(pager.pages_fetched(), 2);
    assert!(pager.next_page().await.unwrap().is_none());
    assert_eq!(server.requests().len(), 3, "a finished pager sends nothing");
}

#[tokio::test]
async fn max_pages_limits_the_walk_and_page_zero_sends_nothing() {
    let server = MockServer::start(vec![MockResponse::json(200, &search_page(1))], true).await;
    let client = plain_client(&server);

    let mut none = client.decisions().search("Untreue").pages(0);
    assert!(none.next_page().await.unwrap().is_none());
    assert!(server.requests().is_empty());

    let mut pager = client.decisions().search("Untreue").pages(2);
    while pager.next_page().await.unwrap().is_some() {}
    assert_eq!(pages_asked(&server), ["1", "2"]);
}

#[tokio::test]
async fn a_search_walk_is_clamped_to_the_ten_pages_the_server_serves() {
    let server = MockServer::start(vec![MockResponse::json(200, &search_page(1))], true).await;
    let client = plain_client(&server);

    let mut pager = client.decisions().search("Untreue").pages(1_000);
    while pager.next_page().await.unwrap().is_some() {}
    assert_eq!(
        pages_asked(&server),
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]
    );

    // A walk that starts late still stops at the cap.
    let server = MockServer::start(vec![MockResponse::json(200, &search_page(1))], true).await;
    let client = plain_client(&server);
    let mut pager = client.decisions().search("Untreue").page(9).pages(50);
    while pager.next_page().await.unwrap().is_some() {}
    assert_eq!(pages_asked(&server), ["9", "10"]);
}

#[tokio::test]
async fn a_pager_keeps_its_place_after_an_error() {
    let problem = r#"{"type":"about:blank","title":"Unauthorized","status":401,"detail":"no","code":"unauthenticated"}"#;
    let server = MockServer::start(
        vec![
            MockResponse::json(401, problem),
            MockResponse::json(200, &search_page(1)),
            MockResponse::json(200, &search_page(0)),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let mut pager = client.decisions().search("Untreue").pages(3);
    assert!(pager.next_page().await.is_err());
    assert!(
        pager.next_page().await.unwrap().is_some(),
        "same page again"
    );
    assert!(pager.next_page().await.unwrap().is_none());
    assert_eq!(pages_asked(&server), ["1", "1", "2"]);
}

#[tokio::test]
async fn a_bad_query_fails_on_the_first_page_before_any_request() {
    let server = MockServer::start(vec![], true).await;
    let client = plain_client(&server);

    let mut pager = client.decisions().search("  ").pages(3);
    let error = pager.next_page().await.unwrap_err();
    assert!(matches!(error, Error::ClientValidation { .. }));
    assert!(server.requests().is_empty());
}

fn citations_page(has_more: bool) -> String {
    let mut body: Value = serde_json::from_str(CITATIONS_BODY).unwrap();
    body["pagination"]["has_more_references"] = json!(has_more);
    body["pagination"]["has_more_referenced_by"] = json!(false);
    body.to_string()
}

#[tokio::test]
async fn a_citation_walk_stops_when_the_page_says_nothing_follows() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, &citations_page(true)),
            MockResponse::json(200, &citations_page(false)),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let mut pager = client.decisions().citations("1 StR 185/01").pages(10);
    let mut count = 0;
    while pager.next_page().await.unwrap().is_some() {
        count += 1;
    }
    assert_eq!(count, 2);
    assert_eq!(pages_asked(&server), ["1", "2"]);
    assert_eq!(
        server.requests()[0].path,
        "/api/v1/decisions/1%20StR%20185%2F01/citations"
    );
}

#[tokio::test]
async fn a_depth_two_citation_walk_is_one_page_and_the_cap_is_twenty() {
    let server =
        MockServer::start(vec![MockResponse::json(200, &citations_page(true))], true).await;
    let client = plain_client(&server);

    let mut pager = client
        .decisions()
        .citations("1 StR 185/01")
        .depth(klaracase::Depth::Two)
        .pages(5);
    while pager.next_page().await.unwrap().is_some() {}
    assert_eq!(server.requests().len(), 1, "page 2 is undefined at depth 2");

    let server =
        MockServer::start(vec![MockResponse::json(200, &citations_page(true))], true).await;
    let client = plain_client(&server);
    let mut pager = client.decisions().citations("1 StR 185/01").pages(500);
    while pager.next_page().await.unwrap().is_some() {}
    assert_eq!(server.requests().len(), 20);
}

#[tokio::test]
async fn wait_until_ready_takes_a_timeout_and_polls_every_two_seconds() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, UPLOADED),
            MockResponse::json(200, EXTRACTING),
            MockResponse::json(200, READY),
        ],
        false,
    )
    .await;
    let time = FakeTime::new();
    let client = client_for(&server, &time);

    let ready = client
        .citation_check_documents()
        .wait_until_ready(
            "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b",
            Duration::from_secs(60),
        )
        .await
        .expect("ready");

    assert!(ready.is_ready());
    assert_eq!(
        *time.sleeps.lock().unwrap(),
        [Duration::from_secs(2), Duration::from_secs(2)]
    );
}

fn temp_file(name: &str, content: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("klaracase-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn from_path_guesses_the_name_and_the_media_type() {
    for (name, media) in [
        ("Schriftsatz.PDF", "application/pdf"),
        (
            "brief.docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        ("notes.md", "text/markdown"),
        ("text.txt", "text/plain"),
    ] {
        let path = temp_file(name, b"content");
        let params = UploadParams::from_path(&path).expect("params");
        assert_eq!(params.filename, name);
        assert_eq!(params.content_type, media);
        assert_eq!(params.bytes(), b"content");
    }
}

#[test]
fn from_path_refuses_an_unknown_extension_and_a_missing_file() {
    let path = temp_file("data.bin", b"x");
    let error = UploadParams::from_path(&path).unwrap_err();
    assert!(matches!(error, Error::ClientValidation { .. }), "{error}");

    let error = UploadParams::from_path(path.with_file_name("missing.pdf")).unwrap_err();
    assert!(matches!(error, Error::ClientValidation { .. }), "{error}");
    assert!(error.to_string().contains("cannot read"));
}

#[tokio::test]
async fn check_file_uploads_waits_and_checks_in_that_order() {
    let path = temp_file("schriftsatz.pdf", b"%PDF-1.7 fake body");
    let server = MockServer::start(
        vec![
            MockResponse::json(202, UPLOADED),
            MockResponse::json(200, EXTRACTING),
            MockResponse::json(200, READY),
            MockResponse::json(200, CHECK_BODY),
        ],
        false,
    )
    .await;
    let time = FakeTime::new();
    let client = client_for(&server, &time);

    let run = client
        .citation_checks()
        .check_file(&path)
        .timeout(Duration::from_secs(30))
        .reference_date("2024-05-01")
        .send()
        .await
        .expect("run");

    assert!(!run.findings.is_empty());
    let requests = server.requests();
    let steps: Vec<(&str, &str)> = requests
        .iter()
        .map(|r| (r.method.as_str(), r.path.as_str()))
        .collect();
    let id = "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b";
    assert_eq!(
        steps,
        [
            ("POST", "/api/v1/citation-check-documents"),
            (
                "GET",
                &format!("/api/v1/citation-check-documents/{id}") as &str
            ),
            (
                "GET",
                &format!("/api/v1/citation-check-documents/{id}") as &str
            ),
            ("POST", "/api/v1/citation-checks"),
        ]
    );
    let body: Value = serde_json::from_slice(&requests[3].body).unwrap();
    assert_eq!(
        body,
        json!({"document_id": id, "reference_date": "2024-05-01"})
    );
    assert!(
        String::from_utf8_lossy(&requests[0].body).contains("%PDF-1.7 fake body"),
        "the file bytes are in the upload"
    );
}

#[tokio::test]
async fn check_file_does_not_check_when_the_document_failed() {
    let path = temp_file("scan.pdf", b"x");
    let server = MockServer::start(
        vec![
            MockResponse::json(202, UPLOADED),
            MockResponse::json(200, FAILED),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let error = client
        .citation_checks()
        .check_file(&path)
        .send()
        .await
        .unwrap_err();

    let Error::DocumentFailed { receipt } = &error else {
        panic!("wrong error: {error}")
    };
    assert_eq!(receipt.status, Some(Open::Known(DocumentStatus::Failed)));
    assert_eq!(error.code(), Some("encrypted_pdf"));
    let paths: Vec<String> = server.requests().iter().map(|r| r.path.clone()).collect();
    assert!(
        !paths.iter().any(|p| p.ends_with("/citation-checks")),
        "{paths:?}"
    );
}

#[tokio::test]
async fn check_file_refuses_a_bad_date_or_file_before_any_request() {
    let path = temp_file("brief.pdf", b"x");
    let server = MockServer::start(vec![], true).await;
    let client = plain_client(&server);

    let error = client
        .citation_checks()
        .check_file(&path)
        .reference_date("May 2024")
        .send()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::ClientValidation { .. }), "{error}");

    let error = client
        .citation_checks()
        .check_file(path.with_file_name("gone.pdf"))
        .send()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::ClientValidation { .. }), "{error}");
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn guidance_get_and_get_with_encode_path_and_send_query() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, GUIDANCE_BODY),
            MockResponse::json(200, GUIDANCE_BODY),
        ],
        true,
    )
    .await;
    let client = plain_client(&server);

    client.guidance().get("R 4.5 EStR").await.expect("get");
    client
        .guidance()
        .get_with(
            "R 4.5 EStR",
            GetGuidanceParams::default()
                .section("R 4.5")
                .max_chars(40_000),
        )
        .await
        .expect("get_with");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/guidance/R%204.5%20EStR");
    assert_eq!(requests[0].raw_query, None);
    assert_eq!(requests[1].path, "/api/v1/guidance/R%204.5%20EStR");
    assert_eq!(
        requests[1].query_pairs(),
        [
            ("section".to_owned(), "R 4.5".to_owned()),
            ("max_chars".to_owned(), "40000".to_owned()),
        ]
    );
}

#[tokio::test]
async fn research_rooms_create_posts_json_body() {
    let server = MockServer::start(vec![MockResponse::json(200, ROOM_BODY)], true).await;
    let client = plain_client(&server);

    let params = CreateResearchRoomParams::new("Wann darf der Vermieter kündigen?")
        .name("Eigenbedarf")
        .source("VIII ZR 45/19")
        .connection(ResearchRoomConnection::new(
            "VIII ZR 45/19",
            "§ 573 BGB",
            "applies_norm",
        ))
        .confirmed(false);

    let res = client
        .research_rooms()
        .create(params)
        .await
        .expect("create");
    assert_eq!(res.status.as_deref(), Some("preview"));

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/research-rooms");
    assert_eq!(requests[0].method, "POST");
    let body: Value = serde_json::from_slice(&requests[0].body).unwrap();
    assert_eq!(body["question"], "Wann darf der Vermieter kündigen?");
    assert_eq!(body["name"], "Eigenbedarf");
    assert_eq!(body["sources"], json!(["VIII ZR 45/19"]));
    assert_eq!(body["confirmed"], false);
}

#[tokio::test]
async fn norm_as_of_query_param_is_sent() {
    let server = MockServer::start(vec![MockResponse::json(200, NORM_BODY)], true).await;
    let client = plain_client(&server);

    client
        .norms()
        .get_with("§ 535 BGB", GetNormParams::default().as_of("2024-01-01"))
        .await
        .expect("get_with");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/norms/%C2%A7%20535%20BGB");
    assert_eq!(
        requests[0].query_pairs(),
        [("as_of".to_owned(), "2024-01-01".to_owned())]
    );
}

#[tokio::test]
async fn cross_type_search_types_query_list_is_sent() {
    let server = MockServer::start(vec![MockResponse::json(200, SEARCH_CROSS_BODY)], true).await;
    let client = plain_client(&server);

    client
        .search("Miete")
        .types([SearchType::Laws, SearchType::Guidance])
        .send()
        .await
        .expect("search");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/search");
    assert_eq!(
        requests[0].query_pairs(),
        [
            ("query".to_owned(), "Miete".to_owned()),
            ("types[]".to_owned(), "laws".to_owned()),
            ("types[]".to_owned(), "guidance".to_owned()),
        ]
    );
}

#[tokio::test]
async fn corpus_facets_supports_guidance_fields() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, FACETS_BODY),
            MockResponse::json(200, FACETS_BODY),
            MockResponse::json(200, FACETS_BODY),
        ],
        true,
    )
    .await;
    let client = plain_client(&server);

    client
        .corpus()
        .facets(FacetField::Issuer, FacetsParams::default())
        .await
        .expect("issuer");
    client
        .corpus()
        .facets(FacetField::GuidanceKind, FacetsParams::default())
        .await
        .expect("guidance_kind");
    client
        .corpus()
        .facets(FacetField::SubjectArea, FacetsParams::default())
        .await
        .expect("subject_area");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/corpus/facets/issuer");
    assert_eq!(requests[1].path, "/api/v1/corpus/facets/guidance_kind");
    assert_eq!(requests[2].path, "/api/v1/corpus/facets/subject_area");
}

#[tokio::test]
async fn reference_values_tatbestandskatalog_search_and_get() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, TATBESTAND_SEARCH_BODY),
            MockResponse::json(200, TATBESTAND_SEARCH_BODY),
            MockResponse::json(200, TATBESTAND_SHOW_BODY),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let search_res = client
        .reference_values()
        .search_tatbestandskatalog(
            TatbestandskatalogSearchParams::default()
                .query("Rotlicht")
                .as_of("2026-12-16")
                .limit(10),
        )
        .await
        .expect("search");
    assert_eq!(search_res.total_returned, Some(1));
    assert_eq!(search_res.has_more, Some(false));
    assert_eq!(search_res.entries.len(), 1);
    assert_eq!(search_res.entries[0].tbnr, "137618");
    assert_eq!(search_res.entries[0].regelsatz_eur, Some(200));
    assert_eq!(search_res.entries[0].points.as_deref(), Some("2"));
    assert_eq!(
        search_res
            .source
            .as_ref()
            .and_then(|s| s.edition.as_deref()),
        Some("15.1 Auflage")
    );
    assert_eq!(search_res.credits.as_ref().and_then(|c| c.cost), Some(0));

    client
        .reference_values()
        .search_tatbestandskatalog(TatbestandskatalogSearchParams::default().tbnr("137618"))
        .await
        .expect("search by tbnr");

    let show_res = client
        .reference_values()
        .get_tatbestandskatalog(
            "137618/test",
            TatbestandskatalogGetParams::default().as_of("2026-12-16"),
        )
        .await
        .expect("get");
    let entry = show_res.entry.as_ref().expect("entry");
    assert_eq!(entry.tbnr, "137618");
    assert_eq!(entry.driving_ban.as_deref(), Some("1 Monat"));
    assert_eq!(entry.probation_category.as_deref(), Some("A"));
    assert_eq!(show_res.as_of.as_deref(), Some("2026-12-16"));

    let requests = server.requests();
    assert_eq!(requests[0].method, "GET");
    assert_eq!(
        requests[0].path,
        "/api/v1/reference-values/tatbestandskatalog"
    );
    assert_eq!(
        requests[0].query_pairs(),
        [
            ("query".to_owned(), "Rotlicht".to_owned()),
            ("as_of".to_owned(), "2026-12-16".to_owned()),
            ("limit".to_owned(), "10".to_owned()),
        ]
    );
    assert_eq!(
        requests[1].query_pairs(),
        [("tbnr".to_owned(), "137618".to_owned())]
    );
    assert_eq!(
        requests[2].path,
        "/api/v1/reference-values/tatbestandskatalog/137618%2Ftest"
    );
    assert_eq!(
        requests[2].query_pairs(),
        [("as_of".to_owned(), "2026-12-16".to_owned())]
    );
}

#[tokio::test]
async fn norm_get_decodes_interstate_treaty_disclosure_block() {
    let server = MockServer::start(vec![MockResponse::json(200, NORM_TREATY_BODY)], true).await;
    let client = plain_client(&server);

    let norm = client
        .norms()
        .get("§ 4 GlüStV 2021")
        .await
        .expect("treaty norm");

    assert_eq!(norm.reference, "§ 4 GlüStV 2021");
    let law = norm.law.as_ref().expect("law");
    assert_eq!(law.source_abbreviation.as_deref(), Some("GlüStV"));
    assert_eq!(law.law_level.as_deref(), Some("LAND"));
    assert_eq!(law.jurisdiction.as_ref().map(Open::as_str), Some("DE-SH"));
    assert_eq!(norm.statutes.as_ref().and_then(|s| s.cap), Some(300));

    let treaty = norm.treaty.as_ref().expect("treaty block");
    assert_eq!(treaty.key.as_deref(), Some("glustv/2021/§4"));
    assert_eq!(
        treaty.work.as_ref().and_then(|w| w.abbreviation.as_deref()),
        Some("GlüStV")
    );
    let edition = treaty.edition.as_ref().expect("edition");
    assert_eq!(edition.label.as_deref(), Some("GlüStV 2021"));
    assert_eq!(edition.lifecycle, Some(Open::Known(Lifecycle::Current)));
    assert_eq!(edition.lands.len(), 16);
    assert_eq!(edition.related_instruments.len(), 2);
    assert_eq!(treaty.other_editions.len(), 1);
    assert_eq!(
        treaty.other_editions[0].lifecycle,
        Some(Open::Known(Lifecycle::Superseded))
    );
    assert_eq!(
        treaty
            .served_copy
            .as_ref()
            .and_then(|c| c.state_code.as_deref()),
        Some("SH")
    );
    assert_eq!(treaty.wording_uncertain, Some(false));
    assert_eq!(
        server.requests()[0].path,
        "/api/v1/norms/%C2%A7%204%20Gl%C3%BCStV%202021"
    );
}

#[tokio::test]
async fn widened_cited_statutes_serialize_on_decision_and_cross_type_search() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, SEARCH_BODY),
            MockResponse::json(200, SEARCH_CROSS_BODY),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let new_statutes = [
        Statute::FeV,
        Statute::StVZO,
        Statute::FZV,
        Statute::PflVG,
        Statute::BKatV,
        Statute::KfzPflVV,
    ];

    client
        .decisions()
        .search("Fahrerlaubnis")
        .cited_statutes(new_statutes)
        .send()
        .await
        .expect("decisions search");

    client
        .search("Pflichtversicherung")
        .cited_statutes(new_statutes)
        .send()
        .await
        .expect("cross-type search");

    let expected_pairs: Vec<(String, String)> =
        ["FeV", "StVZO", "FZV", "PflVG", "BKatV", "KfzPflVV"]
            .into_iter()
            .map(|s| ("cited_statutes[]".to_owned(), s.to_owned()))
            .collect();

    for req in server.requests() {
        let statute_pairs: Vec<(String, String)> = req
            .query_pairs()
            .into_iter()
            .filter(|(k, _)| k == "cited_statutes[]")
            .collect();
        assert_eq!(statute_pairs, expected_pairs);
    }
}

#[tokio::test]
async fn corpus_coverage_keeps_deprecated_empty_sources_and_note() {
    let server = MockServer::start(vec![MockResponse::json(200, COVERAGE_BODY)], true).await;
    let client = plain_client(&server);

    let coverage = client
        .corpus()
        .coverage(CoverageParams::default().branch(Branch::Patent))
        .await
        .expect("coverage");

    let range = &coverage
        .coverage_ranges
        .as_ref()
        .expect("coverage_ranges")
        .ranges[0];
    assert!(range.sources.is_empty());
    assert_eq!(range.note.as_deref(), Some(""));
    assert_eq!(
        server.requests()[0].query_pairs(),
        [("branch".to_owned(), "patent".to_owned())]
    );
}

#[tokio::test]
async fn decisions_search_sends_spruchkoerper_area_and_sort_and_decodes_response() {
    let mut body: Value = serde_json::from_str(SEARCH_BODY).unwrap();
    body["sort"] = json!("most_cited");
    body["results"][0]["procedural_outcomes"] = json!([
        {
            "state": "rechtsmittel_entschieden",
            "pointer_de": "Rechtsmittel entschieden – siehe BGH, VIII ZR 271/17",
            "rechtsmittel_outcome": "aufgehoben",
            "outcome_source": "tenor_pattern",
            "outcome_evidence": "Auf die Revision wird das Urteil aufgehoben.",
            "decided_by": {
                "artifact_id": "0193b0c7-1a2b-7c3d-8e4f-5a6b7c8d9e99",
                "court": "BGH",
                "date": "2018-04-11",
                "aktenzeichen": "VIII ZR 271/17"
            }
        }
    ]);
    body["results"][0]["procedural_outcome_note"] = json!("Procedural fact only.");

    let server = MockServer::start(vec![MockResponse::json(200, &body.to_string())], true).await;
    let client = plain_client(&server);

    let res = client
        .decisions()
        .search("Eigenbedarf Kündigung")
        .spruchkoerper("VIII. Zivilsenat")
        .area("Mietrecht")
        .sort(DecisionSort::MostCited)
        .send()
        .await
        .expect("search");

    assert_eq!(res.sort, Some(Open::Known(DecisionSort::MostCited)));
    let outcomes = res.results[0]
        .procedural_outcomes
        .as_ref()
        .expect("procedural_outcomes");
    assert_eq!(outcomes.len(), 1);
    assert_eq!(
        outcomes[0].state.as_deref(),
        Some("rechtsmittel_entschieden")
    );
    assert_eq!(
        outcomes[0].rechtsmittel_outcome.as_deref(),
        Some("aufgehoben")
    );
    assert_eq!(
        outcomes[0]
            .decided_by
            .as_ref()
            .and_then(|d| d.aktenzeichen.as_deref()),
        Some("VIII ZR 271/17")
    );
    assert_eq!(
        res.results[0].procedural_outcome_note.as_deref(),
        Some("Procedural fact only.")
    );

    assert_eq!(
        server.requests()[0].query_pairs(),
        [
            ("query".to_owned(), "Eigenbedarf Kündigung".to_owned()),
            ("spruchkoerper".to_owned(), "VIII. Zivilsenat".to_owned()),
            ("area".to_owned(), "Mietrecht".to_owned()),
            ("sort".to_owned(), "most_cited".to_owned()),
        ]
    );
}

#[tokio::test]
async fn decisions_get_sends_passages_for_array_and_supports_reporter_id() {
    let mut body: Value = serde_json::from_str(DECISION_BODY).unwrap();
    body["passages_for"] = json!([
        {
            "claim": "Menschenwürde schützt vor Abschuss",
            "matches": [
                {
                    "rn_start": 119,
                    "rn_end": 119,
                    "section": "Gründe",
                    "excerpt": "Die Garantie der Menschenwürde verbietet...",
                    "matched_terms": ["menschenwürde", "abschuss"],
                    "match_strength": "strong"
                }
            ]
        }
    ]);
    body["passages_for_note"] = json!("Local lexical retrieval pointer.");

    let server = MockServer::start(
        vec![
            MockResponse::json(200, DECISION_BODY),
            MockResponse::json(200, &body.to_string()),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    // Strictly optional: omitting passages_for sends no passages_for query parameter.
    let plain = client
        .decisions()
        .get("BVerfGE 115, 118")
        .await
        .expect("get");
    assert!(plain.passages_for.is_none());

    let matched = client
        .decisions()
        .get_with(
            "BVerfGE 115, 118",
            GetDecisionParams::default()
                .passage_for("Menschenwürde schützt vor Abschuss")
                .passage_for("Luftsicherheitsgesetz Verfassungsmäßigkeit"),
        )
        .await
        .expect("get_with");

    let claims = matched.passages_for.as_ref().expect("passages_for");
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].claim, "Menschenwürde schützt vor Abschuss");
    assert_eq!(claims[0].matches.len(), 1);
    assert_eq!(claims[0].matches[0].rn_start, Some(119));
    assert_eq!(claims[0].matches[0].rn_end, Some(119));
    assert_eq!(claims[0].matches[0].section.as_deref(), Some("Gründe"));
    assert_eq!(claims[0].matches[0].match_strength, "strong");
    assert_eq!(
        claims[0].matches[0].matched_terms,
        ["menschenwürde", "abschuss"]
    );
    assert_eq!(
        matched.passages_for_note.as_deref(),
        Some("Local lexical retrieval pointer.")
    );

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/decisions/BVerfGE%20115%2C%20118");
    assert_eq!(requests[0].raw_query, None);
    assert_eq!(requests[1].path, "/api/v1/decisions/BVerfGE%20115%2C%20118");
    assert_eq!(
        requests[1].query_pairs(),
        [
            (
                "passages_for[]".to_owned(),
                "Menschenwürde schützt vor Abschuss".to_owned()
            ),
            (
                "passages_for[]".to_owned(),
                "Luftsicherheitsgesetz Verfassungsmäßigkeit".to_owned()
            ),
        ]
    );
}

#[tokio::test]
async fn corpus_coverage_sends_folded_facet_params_and_preserves_trailing_space() {
    let server = MockServer::start(
        vec![
            MockResponse::json(200, FACETS_BODY),
            MockResponse::json(200, FACETS_BODY),
        ],
        false,
    )
    .await;
    let client = plain_client(&server);

    let court_facets = client
        .corpus()
        .coverage(
            CoverageParams::default()
                .facet_field(FacetField::CourtName)
                .facet_type(FacetType::Decision)
                .facet_prefix("AG "),
        )
        .await
        .expect("court facets");

    assert_eq!(court_facets.field.as_deref(), Some("court_name"));
    assert_eq!(
        court_facets
            .values
            .as_ref()
            .and_then(|v| v.get("BGH"))
            .map(|c| c.value),
        Some(90000)
    );
    assert!(court_facets.extra.is_empty());

    client
        .corpus()
        .coverage(
            CoverageParams::default()
                .facet_field(FacetField::CitedNorms)
                .facet_norm("§ 543 BGB"),
        )
        .await
        .expect("cited_norms facets");

    let requests = server.requests();
    assert_eq!(requests[0].path, "/api/v1/corpus/coverage");
    assert_eq!(
        requests[0].raw_query.as_deref(),
        Some("facet_field=court_name&facet_type=decision&facet_prefix=AG%20")
    );
    assert_eq!(
        requests[1].query_pairs(),
        [
            ("facet_field".to_owned(), "cited_norms".to_owned()),
            ("facet_norm".to_owned(), "§ 543 BGB".to_owned()),
        ]
    );
}

#[tokio::test]
async fn citation_checks_create_sends_issue_seal_and_project_id_and_decodes_seal() {
    let mut body: Value = serde_json::from_str(CHECK_BODY).unwrap();
    body["verification_seal"] = json!({
        "seal_id": "seal_0193b0c7",
        "verify_url": "https://verify.klaracase.de/s/seal_0193b0c7",
        "mode": "citation_check",
        "mode_label": "Citation check",
        "document_sha256": "a".repeat(64),
        "corpus_snapshot_date": "2026-12-24",
        "issued_at": "2026-12-24T12:00:00+00:00",
        "total_citations": 2,
        "verified_count": 2,
        "not_found_count": 0,
        "flagged_count": 0,
        "scope_disclosure": "Citation check attestation (zero-PII SHA-256 verification seal)."
    });
    body["findings"][0]["matched_decision"]["procedural_outcomes"] = json!([
        {
            "state": "rechtsmittel_entschieden",
            "pointer_de": "Rechtsmittel entschieden – siehe BGH, 1 StR 185/01",
            "rechtsmittel_outcome": "zurueckgewiesen",
            "outcome_source": "tenor_pattern",
            "outcome_evidence": "Die Revision wird verworfen."
        }
    ]);
    body["findings"][0]["matched_decision"]["procedural_outcome_note"] =
        json!("Procedural fact only.");

    let server = MockServer::start(vec![MockResponse::json(200, &body.to_string())], true).await;
    let client = plain_client(&server);

    let project_uuid = "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b";
    let run = client
        .citation_checks()
        .create(
            CreateCitationCheckParams::from_text("Siehe BGH 1 StR 185/01 und § 266 StGB.")
                .issue_seal(true)
                .project_id(project_uuid),
        )
        .await
        .expect("create");

    let seal = run.verification_seal.as_ref().expect("verification_seal");
    assert_eq!(seal.seal_id, "seal_0193b0c7");
    assert_eq!(
        seal.verify_url.as_deref(),
        Some("https://verify.klaracase.de/s/seal_0193b0c7")
    );
    assert_eq!(seal.corpus_snapshot_date.as_deref(), Some("2026-12-24"));
    assert_eq!(seal.total_citations, Some(2));
    assert_eq!(seal.verified_count, Some(2));
    assert_eq!(seal.not_found_count, Some(0));
    assert_eq!(seal.flagged_count, Some(0));
    assert!(seal.extra.is_empty());

    let matched = run.findings[0]
        .matched_decision
        .as_ref()
        .expect("matched_decision");
    assert_eq!(matched.procedural_outcomes.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        matched.procedural_outcome_note.as_deref(),
        Some("Procedural fact only.")
    );

    let req_body: Value = serde_json::from_slice(&server.requests()[0].body).unwrap();
    assert_eq!(req_body["issue_seal"], true);
    assert_eq!(req_body["project_id"], project_uuid);
}

#[tokio::test]
async fn research_rooms_create_sends_project_id() {
    let server = MockServer::start(vec![MockResponse::json(200, ROOM_BODY)], true).await;
    let client = plain_client(&server);

    let project_uuid = "0193b0c6-3c4d-7e5f-8a60-7c8d9e0f1a2b";
    let params = CreateResearchRoomParams::new("Wann darf der Vermieter kündigen?")
        .project_id(project_uuid)
        .confirmed(false);

    client
        .research_rooms()
        .create(params)
        .await
        .expect("create");

    let body: Value = serde_json::from_slice(&server.requests()[0].body).unwrap();
    assert_eq!(body["project_id"], project_uuid);
}
