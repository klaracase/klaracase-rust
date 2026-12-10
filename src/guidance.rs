//! Administrative guidance: `GET /guidance/{reference}`.

use serde::{Deserialize, Serialize};

use crate::client::{Klaracase, Request};
use crate::common::Credits;
use crate::encode::{Query, path_segment};
use crate::error::Error;
use crate::open::{Open, response_struct};
use crate::params::option_setters;
use crate::response::Response;
use crate::types::{ArtifactType, Lifecycle};

/// Parameters of [`GuidanceEndpoint::get`] and [`GuidanceEndpoint::get_with`].
///
/// ```
/// use klaracase::GetGuidanceParams;
///
/// let params = GetGuidanceParams::default().section("R 4.5").max_chars(40_000);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct GetGuidanceParams {
    /// Optional anchor inside a set the reference names whole, e.g. `R 4.5` or `Abschn. 3.1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Maximum characters of text to return (default 40000, minimum 500).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_chars: Option<u32>,
}

impl GetGuidanceParams {
    option_setters! {
        direct {
            /// Sets the section anchor, e.g. `R 4.5`.
            text section,
            /// Sets the maximum number of characters to return.
            plain(u32) max_chars,
        }
    }

    fn to_query(&self) -> Query {
        let mut query = Query::new();
        query.push_opt("section", &self.section);
        query.push_opt("max_chars", &self.max_chars);
        query
    }
}

response_struct! {
    /// A section of a guidance text.
    GuidanceSection {
        /// The anchor, for example `R 4.5`.
        opt anchor: String,
        /// The title of the section.
        opt title: String,
    }
}

response_struct! {
    /// Version details of an administrative guidance text.
    GuidanceVersion {
        /// The version id.
        req id: String,
        /// When the source was fetched.
        opt source_fetched_at: String,
        /// Since when this text has been held.
        opt text_held_from: String,
        /// Until when this text was held, if superseded.
        opt text_held_until: String,
    }
}

response_struct! {
    /// Related links of a guidance text.
    GuidanceLinks {
        /// Self REST URL.
        opt self_url: String,
    }
}

response_struct! {
    /// The answer of [`GuidanceEndpoint::get`].
    Guidance {
        /// The artifact id.
        req id: String,
        /// `ADMIN_GUIDANCE`.
        opt artifact_type: Open<ArtifactType>,
        /// The reference as requested.
        opt requested_reference: String,
        /// Citable publication reference or Fundstelle.
        opt fundstelle: String,
        /// Full title of the guidance text.
        opt title: String,
        /// Abbreviation, for example `EStR`.
        opt abbreviation: String,
        /// The issuing authority, for example `BMF`.
        opt issuer: String,
        /// Guidance kind, for example `directive`.
        opt guidance_kind: String,
        /// Date of issue, `YYYY-MM-DD`.
        opt issued_at: String,
        /// Reference number (Geschäftszeichen).
        opt reference_number: String,
        /// Gazette citation, for example `BStBl I 2012 Sondernummer 1`.
        opt gazette_cite: String,
        /// Subject area identifier.
        opt subject_area: String,
        /// Subject area label for display.
        opt subject_area_label: String,
        /// Valid from date, `YYYY-MM-DD`.
        opt valid_from: String,
        /// Lifecycle state, for example `current`.
        opt lifecycle: Open<Lifecycle>,
        /// Basis for lifecycle state verdict.
        opt lifecycle_basis: String,
        /// Predecessor text, if any.
        opt supersedes: String,
        /// Successor text, if superseded.
        opt superseded_by: String,
        /// Upstream URL where the text was retrieved.
        opt source_url: String,
        /// URL in the Klaracase corpus.
        opt corpus_url: String,
        /// Attribution notice for the source.
        opt attribution: String,
        /// Scope of the returned text, for example `section`.
        opt scope: String,
        /// Section information when scope is `section`.
        opt section: GuidanceSection,
        /// The guidance text.
        opt text: String,
        /// Length of the text in characters.
        opt text_length: u64,
        /// Whether the text was truncated by `max_chars`.
        opt truncated: bool,
        /// Version information.
        opt version: GuidanceVersion,
        /// Related links.
        opt links: GuidanceLinks,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost.
        opt credits: Credits,
    }
}

/// The guidance operations. Get it with [`Klaracase::guidance`].
#[derive(Debug, Clone, Copy)]
pub struct GuidanceEndpoint<'a> {
    client: &'a Klaracase,
}

impl Klaracase {
    /// The guidance operations.
    #[must_use]
    pub fn guidance(&self) -> GuidanceEndpoint<'_> {
        GuidanceEndpoint { client: self }
    }
}

impl GuidanceEndpoint<'_> {
    /// Reads one administrative guidance text. `GET /guidance/{reference}`.
    ///
    /// The reference is a citation such as `R 4.5 EStR` or a BMF letter citation, up to 120 characters.
    /// One credit per letter or section per credit period.
    ///
    /// ```no_run
    /// use klaracase::Klaracase;
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let guidance = client.guidance().get("R 4.5 EStR").await?;
    /// println!("{:?}", guidance.title);
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    ///
    /// Any [`Error`] the call returns.
    pub async fn get(&self, reference: &str) -> Result<Response<Guidance>, Error> {
        self.get_with(reference, GetGuidanceParams::default()).await
    }

    /// Reads an administrative guidance text with ready [`GetGuidanceParams`].
    ///
    /// # Errors
    ///
    /// Any [`Error`] the call returns.
    pub async fn get_with(
        &self,
        reference: &str,
        params: GetGuidanceParams,
    ) -> Result<Response<Guidance>, Error> {
        let path = format!("/guidance/{}", path_segment("reference", reference)?);
        self.client
            .execute(Request::get(path, params.to_query()))
            .await
    }
}
