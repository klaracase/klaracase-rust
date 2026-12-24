//! The `schemars` feature: schemas of the request types, as tool definitions need them.

#![cfg(feature = "schemars")]

use klaracase::{
    CitationsParams, CoverageParams, CreateCitationCheckParams, CreateDatapackageParams,
    CreateResearchRoomParams, CrossTypeSearchParams, FacetsParams, GetDecisionParams,
    GetGuidanceParams, GetNormParams, SearchDecisionsParams, TatbestandskatalogGetParams,
    TatbestandskatalogSearchParams,
};
use schemars::{JsonSchema, schema_for};
use serde_json::{Value, json};

fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schema_for!(T)).unwrap()
}

#[test]
fn every_params_type_has_an_object_schema() {
    for (name, schema) in [
        (
            "SearchDecisionsParams",
            schema_of::<SearchDecisionsParams>(),
        ),
        ("GetDecisionParams", schema_of::<GetDecisionParams>()),
        ("CitationsParams", schema_of::<CitationsParams>()),
        (
            "CrossTypeSearchParams",
            schema_of::<CrossTypeSearchParams>(),
        ),
        ("GetNormParams", schema_of::<GetNormParams>()),
        (
            "CreateDatapackageParams",
            schema_of::<CreateDatapackageParams>(),
        ),
        ("CoverageParams", schema_of::<CoverageParams>()),
        ("FacetsParams", schema_of::<FacetsParams>()),
        (
            "CreateCitationCheckParams",
            schema_of::<CreateCitationCheckParams>(),
        ),
        ("GetGuidanceParams", schema_of::<GetGuidanceParams>()),
        (
            "CreateResearchRoomParams",
            schema_of::<CreateResearchRoomParams>(),
        ),
        (
            "TatbestandskatalogSearchParams",
            schema_of::<TatbestandskatalogSearchParams>(),
        ),
        (
            "TatbestandskatalogGetParams",
            schema_of::<TatbestandskatalogGetParams>(),
        ),
    ] {
        assert_eq!(schema["type"], "object", "{name}");
        assert_eq!(
            schema["additionalProperties"], false,
            "{name}: unknown keys are refused"
        );
        assert!(schema["properties"].is_object(), "{name}");
    }
}

#[test]
fn the_search_schema_names_the_fields_the_wire_uses() {
    let schema = schema_of::<SearchDecisionsParams>();
    let properties = schema["properties"].as_object().unwrap();
    for field in [
        "query",
        "court",
        "branch",
        "spruchkoerper",
        "area",
        "sort",
        "document_type",
        "cited_norm",
        "cited_statutes",
        "date_from",
        "date_to",
        "mode",
        "limit",
        "page",
        "bridge",
    ] {
        assert!(properties.contains_key(field), "missing `{field}`");
    }
    let sort_def = schema["$defs"]["DecisionSort"].to_string();
    for value in ["relevance", "most_cited"] {
        assert!(sort_def.contains(value), "`{value}` missing in {sort_def}");
    }
    assert_eq!(schema["required"], json!(["query"]));
    assert!(
        properties["query"]["description"]
            .as_str()
            .unwrap()
            .contains("500"),
        "the doc comment becomes the description"
    );
}

#[test]
fn a_closed_list_is_listed_and_comes_from_the_wire_spelling() {
    let schema = schema_of::<SearchDecisionsParams>();
    let branch = &schema["$defs"]["Branch"];
    let text = branch.to_string();
    for value in ["ordentlich", "verwaltung", "arbeit"] {
        assert!(text.contains(value), "`{value}` missing in {text}");
    }
    // `Open<Branch>` shows the same list, not an extra string alternative.
    let reference = schema["properties"]["branch"].to_string();
    assert!(reference.contains("#/$defs/Branch"), "{reference}");
}

#[test]
fn the_facet_type_field_is_called_type() {
    let schema = schema_of::<FacetsParams>();
    assert!(schema["properties"]["type"].is_object(), "{schema}");
    assert!(schema["properties"].get("type_").is_none());
}

#[test]
fn a_citation_check_needs_text_or_a_document_id() {
    let schema = schema_of::<CreateCitationCheckParams>();
    let properties = schema["properties"].as_object().unwrap();
    for field in [
        "text",
        "document_id",
        "reference_date",
        "issue_seal",
        "project_id",
    ] {
        assert!(properties.contains_key(field), "missing `{field}`");
    }
}

#[test]
fn the_cross_type_search_schema_names_types() {
    let schema = schema_of::<CrossTypeSearchParams>();
    let properties = schema["properties"].as_object().unwrap();
    assert!(properties.contains_key("types"), "missing `types`");
}

#[test]
fn the_norm_schema_names_as_of() {
    let schema = schema_of::<GetNormParams>();
    let properties = schema["properties"].as_object().unwrap();
    assert!(properties.contains_key("as_of"), "missing `as_of`");
    // REST v1 `GET /norms/{reference}` resolves `{reference}` from the path only; `references`
    // in `CONTRACT.md` is an MCP-only Scribe quirk and must never appear on `GetNormParams`.
    assert!(
        !properties.contains_key("references"),
        "`references` is MCP-only and must not be on REST GetNormParams"
    );
}

#[test]
fn the_get_decision_schema_keeps_passages_for_optional() {
    let schema = schema_of::<GetDecisionParams>();
    let properties = schema["properties"].as_object().unwrap();
    assert!(
        properties.contains_key("passages_for"),
        "missing `passages_for`"
    );
    assert!(
        schema.get("required").is_none(),
        "passages_for must stay strictly optional: {schema}"
    );
}

#[test]
fn the_coverage_schema_names_folded_facet_fields() {
    let schema = schema_of::<CoverageParams>();
    let properties = schema["properties"].as_object().unwrap();
    for field in [
        "branch",
        "top",
        "facet_field",
        "facet_type",
        "facet_norm",
        "facet_prefix",
    ] {
        assert!(properties.contains_key(field), "missing `{field}`");
    }
}

#[test]
fn the_research_room_schema_has_required_question() {
    let schema = schema_of::<CreateResearchRoomParams>();
    let properties = schema["properties"].as_object().unwrap();
    for field in [
        "question",
        "sources",
        "name",
        "connections",
        "order",
        "groups",
        "curate",
        "confirmed",
        "project_id",
    ] {
        assert!(properties.contains_key(field), "missing `{field}`");
    }
    assert_eq!(schema["required"], json!(["question"]));
}

#[test]
fn tatbestandskatalog_schemas_name_their_query_fields() {
    let search_schema = schema_of::<TatbestandskatalogSearchParams>();
    let properties = search_schema["properties"].as_object().unwrap();
    for field in ["tbnr", "query", "as_of", "limit"] {
        assert!(properties.contains_key(field), "missing `{field}`");
    }

    let get_schema = schema_of::<TatbestandskatalogGetParams>();
    let get_properties = get_schema["properties"].as_object().unwrap();
    assert!(get_properties.contains_key("as_of"), "missing `as_of`");
}

#[test]
fn statute_schema_lists_widened_traffic_statutes() {
    let schema = schema_of::<SearchDecisionsParams>();
    let statute = schema["$defs"]["Statute"].to_string();
    for code in ["FeV", "StVZO", "FZV", "PflVG", "BKatV", "KfzPflVV"] {
        assert!(statute.contains(code), "`{code}` missing in {statute}");
    }
}
