//! Reference values: KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI).
//!
//! Covers `GET /reference-values/tatbestandskatalog` and
//! `GET /reference-values/tatbestandskatalog/{tbnr}`. Both calls are free (0 credits) and require
//! the `read` token ability.

use serde::{Deserialize, Serialize};

use crate::client::{Klaracase, Request};
use crate::common::Credits;
use crate::encode::{Query, path_segment};
use crate::error::Error;
use crate::open::response_struct;
use crate::params::{check_date, invalid, option_setters, require_text};
use crate::response::Response;

/// Parameters of [`ReferenceValues::search_tatbestandskatalog`].
///
/// Provide `tbnr`, `query`, or both. Leaving both unset fails on the client with
/// [`Error::ClientValidation`] before any request.
///
/// ```
/// use klaracase::TatbestandskatalogSearchParams;
///
/// let params = TatbestandskatalogSearchParams::default()
///     .query("Rotlicht")
///     .as_of("2026-12-16")
///     .limit(10);
/// assert!(params.validate().is_ok());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct TatbestandskatalogSearchParams {
    /// Optional 6-digit Tatbestandsnummer (TBNR), for example `141712`. Required when `query` is
    /// omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tbnr: Option<String>,
    /// Optional German keyword or norm search (2 to 200 characters), for example `Rotlicht` or
    /// `§ 23 StVO`. Required when `tbnr` is omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Optional date (`YYYY-MM-DD`, not in the future): return entries valid on that date instead
    /// of today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Optional maximum entries to return (1 to 25, server default 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl TatbestandskatalogSearchParams {
    option_setters! {
        direct {
            /// Sets the 6-digit Tatbestandsnummer (TBNR).
            text tbnr,
            /// Sets the German keyword or norm search query.
            text query,
            /// Sets the validity date (`YYYY-MM-DD`, not in the future).
            text as_of,
            /// Sets the maximum number of entries to return.
            plain(u32) limit,
        }
    }

    /// Checks the shape of the input without any request: at least one of `tbnr` or `query` must
    /// be given and non-blank, and `as_of` must be formatted `YYYY-MM-DD`.
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] with a message that names the argument.
    pub fn validate(&self) -> Result<(), Error> {
        if self.tbnr.is_none() && self.query.is_none() {
            return Err(invalid("send at least one of `tbnr` or `query`"));
        }
        if let Some(tbnr) = &self.tbnr {
            require_text("tbnr", tbnr)?;
        }
        if let Some(query) = &self.query {
            require_text("query", query)?;
        }
        check_date("as_of", self.as_of.as_deref())
    }

    fn to_query(&self) -> Query {
        let mut query = Query::new();
        query.push_opt("tbnr", &self.tbnr);
        query.push_opt("query", &self.query);
        query.push_opt("as_of", &self.as_of);
        query.push_opt("limit", &self.limit);
        query
    }
}

/// Parameters of [`ReferenceValues::get_tatbestandskatalog`].
///
/// ```
/// use klaracase::TatbestandskatalogGetParams;
///
/// let params = TatbestandskatalogGetParams::default().as_of("2026-12-16");
/// assert!(params.validate().is_ok());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct TatbestandskatalogGetParams {
    /// Optional date (`YYYY-MM-DD`, not in the future): return the entry valid on that date
    /// instead of today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
}

impl TatbestandskatalogGetParams {
    option_setters! {
        direct {
            /// Sets the validity date (`YYYY-MM-DD`, not in the future).
            text as_of,
        }
    }

    /// Checks the shape of the input without any request: `as_of` must be formatted `YYYY-MM-DD`.
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] with a message that names the argument.
    pub fn validate(&self) -> Result<(), Error> {
        check_date("as_of", self.as_of.as_deref())
    }

    fn to_query(&self) -> Query {
        let mut query = Query::new();
        query.push_opt("as_of", &self.as_of);
        query
    }
}

response_struct! {
    /// One entry from the KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI).
    TatbestandskatalogEntry {
        /// The 6-digit Tatbestandsnummer (TBNR), for example `137618`.
        req tbnr: String,
        /// The catalogue offence text.
        opt text: String,
        /// Standard fine (Regelsatz) in EUR, if a fixed amount applies.
        opt regelsatz_eur: u64,
        /// Currency unit, for example `EUR`.
        opt unit: String,
        /// FAER points, as printed in the catalogue (for example `"2"`).
        opt points: String,
        /// Standard driving ban (Fahrverbot), for example `1 Monat`.
        opt driving_ban: String,
        /// Probation category (Probezeit), for example `A` or `B`.
        opt probation_category: String,
        /// Cited statutory provisions (StVO, StVG, BKat, BKatV, etc.).
        opt norms: String,
        /// BKat item number, for example `132.3`.
        opt bkat: String,
        /// Reference to a KBA fine table when a table governs the fine.
        opt table: String,
        /// Additional catalogue qualifier, if any.
        opt qualifier: String,
        /// Date from which this entry is valid (`YYYY-MM-DD`).
        opt valid_from: String,
        /// Date until which this entry is valid (`YYYY-MM-DD`), or `None` while open-ended.
        opt valid_to: String,
        /// Mandatory KBA attribution line for this entry.
        opt attribution: String,
        /// KBA catalogue source URL.
        opt source_url: String,
    }
}

response_struct! {
    /// Echo of the filters applied to a Tatbestandskatalog search.
    TatbestandskatalogFilters {
        /// The TBNR filter applied, if any.
        opt tbnr: String,
        /// The keyword or norm query applied, if any.
        opt query: String,
        /// The limit applied.
        opt limit: u64,
    }
}

response_struct! {
    /// Source metadata and attribution for the KBA Tatbestandskatalog edition served.
    TatbestandskatalogSource {
        /// Publisher name, for example `Kraftfahrt-Bundesamt (KBA)`.
        opt name: String,
        /// Catalogue name, for example `Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI)`.
        opt catalogue: String,
        /// Edition label, for example `15.1 Auflage`.
        opt edition: String,
        /// Edition date (`YYYY-MM-DD`).
        opt as_of: String,
        /// Mandatory attribution line for the catalogue edition.
        opt attribution: String,
        /// KBA catalogue URL.
        opt url: String,
    }
}

response_struct! {
    /// The answer of [`ReferenceValues::search_tatbestandskatalog`].
    TatbestandskatalogSearchResponse {
        /// Matching catalogue entries valid on `as_of`.
        list entries: TatbestandskatalogEntry,
        /// Number of entries returned in this response.
        opt total_returned: u64,
        /// Whether more entries matched beyond `limit`.
        opt has_more: bool,
        /// Validity date applied (`YYYY-MM-DD`).
        opt as_of: String,
        /// Echo of the applied search filters.
        opt filters_applied: TatbestandskatalogFilters,
        /// KBA catalogue source metadata and attribution.
        opt source: TatbestandskatalogSource,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost (always 0 credits).
        opt credits: Credits,
    }
}

response_struct! {
    /// The answer of [`ReferenceValues::get_tatbestandskatalog`].
    TatbestandskatalogShowResponse {
        /// The matching catalogue entry valid on `as_of`.
        opt entry: TatbestandskatalogEntry,
        /// Validity date applied (`YYYY-MM-DD`).
        opt as_of: String,
        /// KBA catalogue source metadata and attribution.
        opt source: TatbestandskatalogSource,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost (always 0 credits).
        opt credits: Credits,
    }
}

/// The reference-value operations. Get it with [`Klaracase::reference_values`].
#[derive(Debug, Clone, Copy)]
pub struct ReferenceValues<'a> {
    client: &'a Klaracase,
}

impl Klaracase {
    /// The reference-value operations (such as the KBA Tatbestandskatalog).
    #[must_use]
    pub fn reference_values(&self) -> ReferenceValues<'_> {
        ReferenceValues { client: self }
    }
}

impl ReferenceValues<'_> {
    /// Searches the KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI).
    /// `GET /reference-values/tatbestandskatalog`. Free (0 credits).
    ///
    /// ```no_run
    /// use klaracase::{Klaracase, TatbestandskatalogSearchParams};
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let found = client
    ///     .reference_values()
    ///     .search_tatbestandskatalog(TatbestandskatalogSearchParams::default().query("Rotlicht"))
    ///     .await?;
    /// for entry in &found.entries {
    ///     println!("{}: {:?} EUR", entry.tbnr, entry.regelsatz_eur);
    /// }
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] for input of the wrong shape, before any request, or any error
    /// the call returns.
    pub async fn search_tatbestandskatalog(
        &self,
        params: TatbestandskatalogSearchParams,
    ) -> Result<Response<TatbestandskatalogSearchResponse>, Error> {
        self.client.checked(params.validate())?;
        self.client
            .execute(Request::get(
                "/reference-values/tatbestandskatalog",
                params.to_query(),
            ))
            .await
    }

    /// Reads one entry from the KBA Bundeseinheitlicher Tatbestandskatalog (BT-KAT-OWI) by its
    /// 6-digit Tatbestandsnummer. `GET /reference-values/tatbestandskatalog/{tbnr}`. Free (0
    /// credits).
    ///
    /// ```no_run
    /// use klaracase::{Klaracase, TatbestandskatalogGetParams};
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let answer = client
    ///     .reference_values()
    ///     .get_tatbestandskatalog("137618", TatbestandskatalogGetParams::default())
    ///     .await?;
    /// println!("{:?}", answer.entry.as_ref().and_then(|e| e.regelsatz_eur));
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] for input of the wrong shape, before any request, or any error
    /// the call returns (including 404 when no entry is valid on `as_of`).
    pub async fn get_tatbestandskatalog(
        &self,
        tbnr: &str,
        params: TatbestandskatalogGetParams,
    ) -> Result<Response<TatbestandskatalogShowResponse>, Error> {
        self.client.checked(params.validate())?;
        let path = format!(
            "/reference-values/tatbestandskatalog/{}",
            path_segment("tbnr", tbnr)?
        );
        self.client
            .execute(Request::get(path, params.to_query()))
            .await
    }
}
