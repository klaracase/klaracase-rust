//! Corpus facts: `GET /corpus/coverage` and `GET /corpus/facets/{field}`. Both are free.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::client::{Klaracase, Request};
use crate::common::{Count, Credits};
use crate::encode::{Query, path_segment};
use crate::error::Error;
use crate::open::{Open, response_struct};
use crate::params::{invalid, option_setters, require_text};
use crate::response::Response;
use crate::types::{Branch, FacetField, FacetType};

/// Parameters of [`Corpus::coverage`].
///
/// ```
/// use klaracase::{Branch, CoverageParams};
///
/// let params = CoverageParams::default().branch(Branch::Sozial).top(10);
/// assert!(params.validate().is_ok());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct CoverageParams {
    /// Scope the report to one Gerichtsbarkeit. Omit it to report every branch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<Open<Branch>>,
    /// Cap on the per-court rows, busiest first. The server default is 20 and the maximum is 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<u32>,
    /// Optional: return indexed filter values for one field instead of coverage totals, for
    /// example [`FacetField::CourtName`] or [`FacetField::CitedNorms`].
    /// [`FacetField::CitedNorms`] requires `facet_norm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_field: Option<Open<FacetField>>,
    /// Optional artifact scope for `facet_field`: `decision` or `law`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_type: Option<Open<FacetType>>,
    /// Required when `facet_field` is [`FacetField::CitedNorms`]: norm family to list, for example
    /// `§ 543 BGB` (server max 120 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_norm: Option<String>,
    /// Optional case-insensitive prefix filter for `facet_field` (trailing space counts, for
    /// example `"AG "`; server max 120 characters). Never trimmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_prefix: Option<String>,
}

impl CoverageParams {
    option_setters! {
        direct {
            /// Scopes the report to one Gerichtsbarkeit.
            open(Branch) branch,
            /// Caps the per-court rows.
            plain(u32) top,
            /// Requests indexed filter values for one field instead of coverage totals.
            open(FacetField) facet_field,
            /// Scopes `facet_field` to `decision` or `law`.
            open(FacetType) facet_type,
            /// Names the norm family when `facet_field` is `cited_norms`.
            text facet_norm,
            /// Case-insensitive prefix filter for `facet_field`. Trailing spaces are kept intact.
            text facet_prefix,
        }
    }

    /// Checks the shape of the input without any request: `facet_norm` must be present and
    /// non-blank when `facet_field` is [`FacetField::CitedNorms`].
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] with a message that names the argument.
    pub fn validate(&self) -> Result<(), Error> {
        if self
            .facet_field
            .as_ref()
            .is_some_and(|field| *field == FacetField::CitedNorms)
        {
            match self.facet_norm.as_deref() {
                Some(norm) => require_text("facet_norm", norm)?,
                None => {
                    return Err(invalid(
                        "`facet_norm` is required when `facet_field` is `cited_norms`",
                    ));
                }
            }
        }
        Ok(())
    }

    fn to_query(&self) -> Query {
        let mut query = Query::new();
        query.push_opt("branch", &self.branch);
        query.push_opt("top", &self.top);
        query.push_opt("facet_field", &self.facet_field);
        query.push_opt("facet_type", &self.facet_type);
        query.push_opt("facet_norm", &self.facet_norm);
        query.push_opt("facet_prefix", &self.facet_prefix);
        query
    }
}

response_struct! {
    /// One court in the coverage report.
    CourtCoverage {
        /// The court short form.
        req court: String,
        /// The Gerichtsbarkeit.
        opt branch: String,
        /// How many decisions.
        opt count: Count,
        /// The earliest decision month, for example `1950-10`.
        opt earliest: String,
        /// The latest decision month.
        opt latest: String,
        /// The year the court was founded, the floor for its dates.
        opt court_founding_year: u64,
        /// Where the founding year comes from.
        opt court_founding_basis: String,
        /// Whether the corpus holds dates below that floor.
        opt has_dates_below_floor: bool,
    }
}

response_struct! {
    /// How the decisions of a branch spread over instances.
    InstanceMix {
        /// Federal courts.
        opt federal: Count,
        /// Appellate courts.
        opt appellate: Count,
        /// First-instance and regional courts.
        opt first_instance_and_regional: Count,
        /// Everything else.
        opt other: Count,
        /// A note in German with the shares.
        opt note: String,
    }
}

response_struct! {
    /// One branch in the coverage report.
    BranchCoverage {
        /// The Gerichtsbarkeit slug.
        req branch: String,
        /// How many decisions.
        opt count: Count,
        /// The earliest decision month.
        opt earliest: String,
        /// The latest decision month.
        opt latest: String,
        /// The year the weakest court of the branch was founded.
        opt court_founding_year: u64,
        /// Where the founding year comes from.
        opt court_founding_basis: String,
        /// Whether the corpus holds dates below that floor.
        opt has_dates_below_floor: bool,
        /// The split by instance.
        opt instance_mix: InstanceMix,
        /// The busiest courts of the branch.
        list top_courts: CourtCoverage,
    }
}

response_struct! {
    /// One ingestion range: what the corpus holds for a court or bucket.
    CoverageRange {
        /// The bucket name, for example `BGH_STRAFRECHT`.
        opt bucket: String,
        /// The court short form.
        opt court: String,
        /// A label for display.
        opt label: String,
        /// The first date the range covers.
        opt from: String,
        /// The last date the range covers. `None` is an open end, not an unknown one.
        opt until: String,
        /// Deprecated: always empty since API 0.125.0.
        list sources: String,
        /// Whether the range is exhaustive.
        opt exhaustive: bool,
        /// Whether scanned pages went through text recognition.
        opt ocr: bool,
        /// Deprecated: always empty since API 0.125.0.
        opt note: String,
        /// The earliest decision the corpus holds in this range.
        opt holdings_earliest: String,
    }
}

response_struct! {
    /// The ingestion boundary every `out_of_coverage` verdict is decided against.
    CoverageRanges {
        /// A note.
        opt note: String,
        /// What the ranges cover.
        opt scope: String,
        /// When the ranges were verified.
        opt verified_at: String,
        /// The ranges.
        list ranges: CoverageRange,
    }
}

response_struct! {
    /// Which statutes the corpus does not hold.
    LawCoverage {
        /// A note.
        opt note: String,
        /// EU law the corpus holds.
        list eu: String,
        /// International law the corpus holds.
        list international: String,
    }
}

response_struct! {
    /// The answer of [`Corpus::coverage`].
    CorpusCoverage {
        /// All decisions.
        opt total_decisions: Count,
        /// Per branch.
        list branches: BranchCoverage,
        /// Per court, busiest first.
        list courts: CourtCoverage,
        /// How many court rows this answer holds.
        opt courts_returned: u64,
        /// How many courts exist.
        opt courts_total: u64,
        /// A note in German about the earliest decisions held per branch.
        opt corpus_floors: String,
        /// The ingestion boundary.
        opt coverage_ranges: CoverageRanges,
        /// When the figures were computed.
        opt as_of: String,
        /// Caveats for filters.
        opt filter_coverage_caveats: String,
        /// Statute coverage.
        opt law_coverage: LawCoverage,
        /// When `facet_field` was set: the field that was listed.
        opt field: String,
        /// When `facet_field` was set: what the field applies to, for example `DECISION`.
        opt applies_to: String,
        /// When `facet_field` was set: value to count, busiest first.
        opt values: FacetValues,
        /// When `facet_field` was set: how many values exist.
        opt total_values: u64,
        /// When `facet_field` was set: whether `values` was cut at `value_limit`.
        opt truncated: bool,
        /// When `facet_field` was set: the most values one answer holds.
        opt value_limit: u64,
        /// When `facet_field` was set: what the counts count.
        opt count_basis: String,
        /// When `facet_field` is `cited_norms`: the canonical norm that was listed.
        opt norm: String,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost.
        opt credits: Credits,
    }
}

/// Facet values with their counts, in the order the server sent them (busiest first).
///
/// A `BTreeMap` would sort by name and lose that order. Use [`FacetValues::get`] to look one up and
/// [`FacetValues::iter`] to walk them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FacetValues(pub Vec<(String, Count)>);

impl FacetValues {
    /// The count of one facet value, or `None` when the value is absent.
    #[must_use]
    pub fn get(&self, value: &str) -> Option<&Count> {
        self.0
            .iter()
            .find(|(name, _)| name == value)
            .map(|(_, count)| count)
    }

    /// The values and counts in server order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Count)> {
        self.0.iter().map(|(name, count)| (name.as_str(), count))
    }

    /// How many values this answer holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// True when the answer holds no value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for FacetValues {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, count)| (name, count)))
    }
}

impl<'de> Deserialize<'de> for FacetValues {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let map = Map::<String, Value>::deserialize(deserializer)?;
        map.into_iter()
            .map(|(name, raw)| {
                serde_json::from_value::<Count>(raw)
                    .map(|count| (name, count))
                    .map_err(D::Error::custom)
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

response_struct! {
    /// The answer of [`Corpus::facets`].
    Facets {
        /// The field that was listed.
        req field: String,
        /// What the field applies to, for example `DECISION`.
        opt applies_to: String,
        /// Value to count, busiest first.
        dflt values: FacetValues,
        /// How many values exist.
        opt total_values: u64,
        /// Whether `values` was cut at `value_limit`.
        opt truncated: bool,
        /// The most values one answer holds.
        opt value_limit: u64,
        /// What the counts count.
        opt count_basis: String,
        /// When the figures were computed.
        opt as_of: String,
        /// For `cited_norms`: the canonical norm that was listed.
        opt norm: String,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost.
        opt credits: Credits,
    }
}

/// Parameters of [`Corpus::facets`].
///
/// ```
/// use klaracase::{FacetType, FacetsParams};
///
/// let params = FacetsParams::default().facet_type(FacetType::Decision).prefix("BG");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct FacetsParams {
    /// Restrict the counts to one artifact type. Ignored for `cited_norms`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<Open<FacetType>>,
    /// Required with [`FacetField::CitedNorms`]: the norm whose family to list, for example
    /// `§ 543 BGB`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub norm: Option<String>,
    /// Case-insensitive prefix filter. A trailing space counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

impl FacetsParams {
    option_setters! {
        direct {
            /// Names the norm whose family to list. Required with `cited_norms`.
            text norm,
            /// Filters the values by a case-insensitive prefix.
            text prefix,
        }
    }

    /// Restricts the counts to one artifact type. Ignored for `cited_norms`. The field is `type_`
    /// because `type` is a Rust keyword.
    #[must_use]
    pub fn facet_type(mut self, facet_type: impl Into<Open<FacetType>>) -> Self {
        self.type_ = Some(facet_type.into());
        self
    }

    fn to_query(&self) -> Query {
        let mut query = Query::new();
        query.push_opt("type", &self.type_);
        query.push_opt("norm", &self.norm);
        query.push_opt("prefix", &self.prefix);
        query
    }
}

/// The corpus operations. Get it with [`Klaracase::corpus`].
#[derive(Debug, Clone, Copy)]
pub struct Corpus<'a> {
    client: &'a Klaracase,
}

impl Klaracase {
    /// The corpus operations: coverage and facets. Both are free.
    #[must_use]
    pub fn corpus(&self) -> Corpus<'_> {
        Corpus { client: self }
    }
}

impl Corpus<'_> {
    /// Reports what the corpus holds. `GET /corpus/coverage`. Free.
    ///
    /// ```no_run
    /// use klaracase::{CoverageParams, Klaracase};
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let coverage = client.corpus().coverage(CoverageParams::default().top(5)).await?;
    /// for court in &coverage.courts {
    ///     println!("{} {:?}", court.court, court.count.as_ref().map(|c| c.value));
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn coverage(
        &self,
        params: CoverageParams,
    ) -> Result<Response<CorpusCoverage>, Error> {
        self.client.checked(params.validate())?;
        self.client
            .execute(Request::get("/corpus/coverage", params.to_query()))
            .await
    }

    /// Lists the values of a filterable field with counts. `GET /corpus/facets/{field}`. Free.
    /// Use it to find values that exist before you filter a search.
    ///
    /// ```no_run
    /// use klaracase::{FacetField, FacetsParams, Klaracase};
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let courts = client
    ///     .corpus()
    ///     .facets(FacetField::CourtName, FacetsParams::default().prefix("BG"))
    ///     .await?;
    /// println!("{:?}", courts.values.get("BGH"));
    /// # Ok(()) }
    /// ```
    pub async fn facets(
        &self,
        field: FacetField,
        params: FacetsParams,
    ) -> Result<Response<Facets>, Error> {
        let path = format!("/corpus/facets/{}", path_segment("field", field.as_str())?);
        self.client
            .execute(Request::get(path, params.to_query()))
            .await
    }
}
