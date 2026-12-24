//! Statute norms: `GET /norms/{reference}`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::client::{Klaracase, Request};
use crate::common::Credits;
use crate::encode::{Query, path_segment};
use crate::error::Error;
use crate::open::{Open, response_struct};
use crate::params::{check_date, option_setters};
use crate::response::Response;
use crate::types::{Jurisdiction, Lifecycle};

/// Parameters of [`Norms::get`] and [`Norms::get_with`].
///
/// REST v1 resolves a single `{reference}` from the path (`references` batching in `CONTRACT.md`
/// is an MCP-only Scribe quirk and is not accepted on `GET /norms/{reference}`).
///
/// ```
/// use klaracase::{GetNormParams, Jurisdiction};
///
/// let params = GetNormParams::default().jurisdiction(Jurisdiction::Eu);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct GetNormParams {
    /// `DE` or `EU`. Read only when the abbreviation is ambiguous.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<Open<Jurisdiction>>,
    /// Optional date `YYYY-MM-DD` for historical consolidation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
}

impl GetNormParams {
    option_setters! {
        direct {
            /// Picks the jurisdiction when the abbreviation is ambiguous.
            open(Jurisdiction) jurisdiction,
            /// Sets the historical consolidation date `YYYY-MM-DD`.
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
        query.push_opt("jurisdiction", &self.jurisdiction);
        query.push_opt("as_of", &self.as_of);
        query
    }
}

response_struct! {
    /// The statute a norm belongs to.
    NormLaw {
        /// The artifact id of the statute.
        req id: String,
        /// The abbreviation, for example `BGB`.
        opt abbreviation: String,
        /// The abbreviation the source uses.
        opt source_abbreviation: String,
        /// The official name.
        opt official_name: String,
        /// The level of the law, for example `BUND`.
        opt law_level: String,
        /// The jurisdiction code.
        opt jurisdiction: Open<Jurisdiction>,
        /// Where the text comes from.
        opt source_url: String,
        /// For example `confirmed`.
        opt upstream_status: String,
        /// When the source was last seen.
        opt upstream_last_seen_at: String,
        /// Since when the source has been missing, if it is.
        opt upstream_missing_since: String,
    }
}

response_struct! {
    /// The text of one norm.
    NormBody {
        /// The number, for example `§ 535`.
        opt number: String,
        /// The title.
        opt title: String,
        /// Whether the text is current.
        opt lifecycle: Open<Lifecycle>,
        /// The full current text.
        opt text: String,
        /// The Absatz numbers.
        list absatz_identifiers: String,
        /// The length of the text in characters.
        opt chars: u64,
    }
}

response_struct! {
    /// The version of a norm the API served.
    NormVersion {
        /// The version id.
        req id: String,
        /// The date of the last amendment.
        opt last_amendment_date: String,
        /// Where the amendment date comes from.
        opt last_amendment_date_basis: String,
        /// When the source was fetched.
        opt source_fetched_at: String,
        /// When the source was last seen.
        opt source_last_seen_at: String,
        /// The historical consolidation date if requested.
        opt as_of: String,
        /// Date this version's text was held from.
        opt text_held_from: String,
        /// Date this version's text was held until, if superseded.
        opt text_held_until: String,
    }
}

response_struct! {
    /// The norms next to this one.
    NormNeighbours {
        /// The previous norm.
        opt previous: String,
        /// The next norm.
        opt next: String,
    }
}

response_struct! {
    /// A ready-made follow-up call: an MCP tool name and its arguments.
    ToolHint {
        /// The MCP tool name.
        opt tool: String,
        /// The arguments to pass.
        opt arguments: Map<String, Value>,
    }
}

response_struct! {
    /// Related links.
    NormLinks {
        /// A ready-made search for decisions that cite this norm.
        opt decisions_citing: ToolHint,
        /// The REST path of that search.
        opt decisions_citing_url: String,
        /// The REST path of this norm.
        opt self_url: String,
    }
}

response_struct! {
    /// Whether a requested Absatz or Satz qualifier exists in the norm.
    QualifierCheck {
        /// The qualifier kind, for example `Abs.`.
        #[serde(rename = "type")]
        opt kind: String,
        /// The qualifier value, for example `1`.
        opt value: String,
        /// Whether the API looked for it.
        opt checked: bool,
        /// Whether it exists in the text.
        opt present: bool,
    }
}

response_struct! {
    /// Daily statute allowance status.
    NormStatutes {
        /// How many statute reads remain today.
        opt remaining: u64,
        /// The daily cap.
        opt cap: u64,
        /// When the allowance resets (ISO 8601).
        opt resets_at: String,
        /// Scope of the allowance.
        opt scope: String,
    }
}

response_struct! {
    /// The interstate treaty work a treaty norm belongs to.
    NormTreatyWork {
        /// Machine identifier of the treaty work, for example `glustv`.
        opt key: String,
        /// Title of the treaty work.
        opt title: String,
        /// Common abbreviation of the treaty work, for example `GlüStV`.
        opt abbreviation: String,
    }
}

response_struct! {
    /// Publishing treaty or amending instrument metadata for a treaty edition.
    NormTreatyInstrument {
        /// Title of the publishing treaty or amending treaty.
        opt title: String,
        /// Signing date (`YYYY-MM-DD`), or `None` when signing dates vary across Länder.
        opt signed_on: String,
        /// Additional signing context when no single signing date applies.
        opt signed_note: String,
        /// Single gazette reference if applicable, or `None` when published per Land.
        opt gazette_reference: String,
        /// Note on gazette publication.
        opt gazette_note: String,
    }
}

response_struct! {
    /// Latest amending treaty reflected in a treaty edition.
    NormTreatyStand {
        /// Name of the amending treaty.
        opt instrument: String,
        /// Effective date of the amending treaty (`YYYY-MM-DD`).
        opt in_force_from: String,
    }
}

response_struct! {
    /// An amending treaty associated with a treaty edition.
    NormTreatyRelatedInstrument {
        /// Title of the amending treaty.
        opt title: String,
        /// Signing date or signing range text.
        opt signed: String,
        /// Effective date of the amending treaty (`YYYY-MM-DD`), if in force.
        opt in_force_from: String,
        /// Context note for this amending treaty.
        opt note: String,
    }
}

response_struct! {
    /// One participating Land entry for an interstate treaty edition.
    NormTreatyLand {
        /// Two-letter ISO Land code, for example `SH` or `BY`.
        opt state_code: String,
        /// In-force date for this Land (`YYYY-MM-DD`).
        opt in_force_from: String,
        /// Land approval law or parliamentary consent.
        opt approval: String,
        /// Land gazette citation.
        opt gazette_reference: String,
        /// Entry-into-force notice in the Land gazette.
        opt notice: String,
        /// Verification status for this Land entry (`official`, `lead`, or `not_found`).
        opt status: String,
    }
}

response_struct! {
    /// Edition details of an interstate treaty (Staatsvertrag).
    NormTreatyEdition {
        /// Edition identifier, for example `2021`.
        opt key: String,
        /// Edition citation label, for example `GlüStV 2021`.
        opt label: String,
        /// Official title of this edition.
        opt official_title: String,
        /// Publishing instrument metadata.
        opt instrument: NormTreatyInstrument,
        /// Edition in-force start date (`YYYY-MM-DD`).
        opt in_force_from: String,
        /// Edition in-force end date (`YYYY-MM-DD`), or `None` while in force.
        opt in_force_until: String,
        /// Edition lifecycle as of the call date (`current`, `superseded`, or `repealed`).
        opt lifecycle: Open<Lifecycle>,
        /// Latest amending treaty reflected in this edition.
        opt stand: NormTreatyStand,
        /// Amending treaties associated with this edition.
        list related_instruments: NormTreatyRelatedInstrument,
        /// Participating Länder with their individual in-force dates, approval laws and gazette
        /// citations.
        list lands: NormTreatyLand,
    }
}

response_struct! {
    /// Validity window of the served interstate treaty text slice.
    NormTreatyVersion {
        /// Start date of the served treaty version slice (`YYYY-MM-DD`).
        opt from: String,
        /// End date of the served treaty version slice (`YYYY-MM-DD`), or `None` while open-ended.
        opt until: String,
    }
}

response_struct! {
    /// Another edition of the same interstate treaty work.
    NormTreatyOtherEdition {
        /// Edition identifier, for example `2012`.
        opt edition: String,
        /// Edition citation label, for example `GlüStV 2012`.
        opt label: String,
        /// Edition in-force start date (`YYYY-MM-DD`).
        opt in_force_from: String,
        /// Edition in-force end date (`YYYY-MM-DD`), or `None` while in force.
        opt in_force_until: String,
        /// Edition lifecycle (`current`, `superseded`, or `repealed`).
        opt lifecycle: Open<Lifecycle>,
        /// Whether this other edition also holds the requested provision.
        opt holds_provision: bool,
    }
}

response_struct! {
    /// The Land portal copy from which the served interstate treaty text was read.
    NormTreatyServedCopy {
        /// Two-letter code of the Land whose portal copy was served.
        opt state_code: String,
        /// Whether this Land is the edition default (`reference_land`) or a per-provision override
        /// (`provision_exception`).
        opt pinned_as: String,
        /// Land portal page for the served copy, if recorded.
        opt source_url: String,
        /// Date the served Land copy was retrieved (`YYYY-MM-DD`).
        opt retrieved_at: String,
        /// Validity start stated on the Land portal copy (`YYYY-MM-DD`).
        opt valid_from: String,
        /// Validity end stated on the Land portal copy (`YYYY-MM-DD`), or `None`.
        opt valid_to: String,
    }
}

response_struct! {
    /// Interstate treaty (Staatsvertrag) disclosure block on [`Norm`].
    ///
    /// Present only when the served norm belongs to an interstate treaty; absent on federal and EU
    /// norms.
    NormTreaty {
        /// Stable provision key within the edition, for example `glustv/2021/§4`.
        opt key: String,
        /// Stable version key including the served slice start date.
        opt version_key: String,
        /// Treaty work metadata.
        opt work: NormTreatyWork,
        /// Served edition details, participating Länder and amending instruments.
        opt edition: NormTreatyEdition,
        /// How the edition was chosen (`citation`, `date`, or `only_edition_holding_provision`).
        opt edition_selected_by: String,
        /// Date (`YYYY-MM-DD`) used to choose the edition and text version.
        opt date_used: String,
        /// Served treaty version slice validity window.
        opt version: NormTreatyVersion,
        /// Other editions of the same treaty work.
        list other_editions: NormTreatyOtherEdition,
        /// Land portal copy from which the served text was read.
        opt served_copy: NormTreatyServedCopy,
        /// Machine token stating the reading status (for example
        /// `unofficial_consolidated_reading`).
        opt reading: String,
        /// Human-readable caveat that this is an unofficial consolidated reading from one Land
        /// copy and each Land gazette is authoritative.
        opt reading_notice: String,
        /// Note that Land implementing laws (Ausführungsgesetze) are separate state law and not
        /// included here.
        opt implementing_laws_note: String,
        /// True when an unresolved substantive wording difference across Land copies is open on
        /// this provision.
        opt wording_uncertain: bool,
        /// Details of any open wording difference when `wording_uncertain` is true.
        opt wording_note: String,
        /// Provision-specific caveat, if any.
        opt provision_note: String,
    }
}

response_struct! {
    /// The answer of [`Norms::get`].
    Norm {
        /// The reference as the corpus spells it.
        req reference: String,
        /// The reference you asked for.
        opt requested_reference: String,
        /// URL in the Klaracase corpus.
        opt corpus_url: String,
        /// The statute.
        opt law: NormLaw,
        /// The text of the norm.
        opt norm: NormBody,
        /// The Absatz or Satz qualifiers you asked for, and whether they were found.
        list requested_qualifiers: QualifierCheck,
        /// The version served.
        opt version: NormVersion,
        /// The norms next to this one.
        opt neighbours: NormNeighbours,
        /// Related links.
        opt links: NormLinks,
        /// Interstate treaty (Staatsvertrag) disclosure block. Present only for interstate
        /// treaties; `None` for federal and EU norms.
        opt treaty: NormTreaty,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// What the call cost.
        opt credits: Credits,
        /// Daily statute allowance status.
        opt statutes: NormStatutes,
    }
}

/// The norm operations. Get it with [`Klaracase::norms`].
#[derive(Debug, Clone, Copy)]
pub struct Norms<'a> {
    client: &'a Klaracase,
}

impl Klaracase {
    /// The norm operations.
    #[must_use]
    pub fn norms(&self) -> Norms<'_> {
        Norms { client: self }
    }
}

impl Norms<'_> {
    /// Reads the current text of one norm. `GET /norms/{reference}`. The reference is a citation
    /// such as `§ 535 BGB`, `Art. 6 DSGVO` or `§ 4 GlüStV 2021`, up to 120 characters. Free within
    /// the daily statute allowance.
    ///
    /// ```no_run
    /// use klaracase::Klaracase;
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let norm = client.norms().get("Art. 6 DSGVO").await?;
    /// println!("{:?}", norm.norm.as_ref().and_then(|n| n.text.as_deref()));
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    ///
    /// Any [`Error`] the call returns.
    pub async fn get(&self, reference: &str) -> Result<Response<Norm>, Error> {
        self.get_with(reference, GetNormParams::default()).await
    }

    /// Reads a norm with ready [`GetNormParams`], for example to pick the jurisdiction when the
    /// abbreviation is ambiguous or pass an `as_of` date.
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] for input of the wrong shape, before any request, or any error
    /// the call returns.
    pub async fn get_with(
        &self,
        reference: &str,
        params: GetNormParams,
    ) -> Result<Response<Norm>, Error> {
        self.client.checked(params.validate())?;
        let path = format!("/norms/{}", path_segment("reference", reference)?);
        self.client
            .execute(Request::get(path, params.to_query()))
            .await
    }
}
