#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod citation_checks;
mod client;
mod common;
mod corpus;
mod datapackages;
mod decisions;
mod deprecation;
mod documents;
mod encode;
mod error;
mod guidance;
mod norms;
mod open;
mod pager;
mod params;
mod reference_values;
mod research_rooms;
mod response;
mod retry;
mod search;
mod types;

pub use citation_checks::{
    CheckFileRequest, CheckProgress, CheckScope, CitationCheckRun, CitationChecks,
    CreateCitationCheckParams, Evidence, Extraction, Finding, MatchedDecision, ReasonCount,
    UniqueCitation, VerificationSeal,
};
pub use client::{ClientBuilder, Klaracase};
pub use common::{ApiBudget, Count, Credits, QueryExpansion, Snippet};
pub use corpus::{
    BranchCoverage, Corpus, CorpusCoverage, CourtCoverage, CoverageParams, CoverageRange,
    CoverageRanges, FacetValues, Facets, FacetsParams, InstanceMix, LawCoverage,
};
pub use datapackages::{
    CreateDatapackageParams, Datapackage, Datapackages, EdgeAccounting, PackageDecision,
};
pub use decisions::{
    AvailableRange, CitationEdge, CitationGraph, CitationPagination, CitationSource,
    CitationsParams, CitationsRequest, CorpusRef, Decision, DecisionHit, DecisionMetadata,
    DecisionPassageClaimMatch, DecisionPassageMatch, DecisionSearchResults, Decisions,
    GetDecisionParams, ProceduralOutcome, ProceduralOutcomeDecidedBy, ReturnedRange,
    SearchDecisionsParams, SearchRequest,
};
pub use deprecation::{DeprecationNotice, reset_deprecation_guard};
pub use documents::{CitationCheckDocuments, DocumentReceipt, UploadParams, WaitParams};
pub use error::{
    Candidate, EDITION_NOT_IN_FORCE_CODE, Error, FEATURE_DISABLED_BY_ORGANIZATION_CODE,
    PLAN_REQUIRED_CODE, Problem, RESELLER_TENANT_FORBIDDEN_CODE, STATUTE_CAP_CODE, VOLUME_CAP_CODE,
};
pub use guidance::{
    GetGuidanceParams, Guidance, GuidanceEndpoint, GuidanceLinks, GuidanceSection, GuidanceVersion,
};
pub use norms::{
    GetNormParams, Norm, NormBody, NormLaw, NormLinks, NormNeighbours, NormStatutes, NormTreaty,
    NormTreatyEdition, NormTreatyInstrument, NormTreatyLand, NormTreatyOtherEdition,
    NormTreatyRelatedInstrument, NormTreatyServedCopy, NormTreatyStand, NormTreatyVersion,
    NormTreatyWork, NormVersion, Norms, QualifierCheck, ToolHint,
};
pub use open::{Open, WireValue};
pub use pager::Pager;
pub use reference_values::{
    ReferenceValues, TatbestandskatalogEntry, TatbestandskatalogFilters,
    TatbestandskatalogGetParams, TatbestandskatalogSearchParams, TatbestandskatalogSearchResponse,
    TatbestandskatalogShowResponse, TatbestandskatalogSource,
};
pub use research_rooms::{
    CreateResearchRoomParams, ResearchRoom, ResearchRoomAllowance, ResearchRoomConnection,
    ResearchRoomCounts, ResearchRoomDroppedConnection, ResearchRoomGroup, ResearchRoomOrganization,
    ResearchRoomPrice, ResearchRooms,
};
pub use response::{Extras, Response, ResponseMeta};
pub use retry::{Clock, SleepFuture, Sleeper, SystemClock};
pub use search::{
    CrossTypeSearchParams, CrossTypeSearchRequest, CrossTypeSearchResults, GuidanceHit, LawHit,
    SearchSections, SectionTotals, SectionTotalsBySection,
};
pub use types::*;

#[cfg(feature = "tokio")]
pub use retry::TokioSleeper;
