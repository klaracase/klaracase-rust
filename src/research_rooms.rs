//! Research rooms: `POST /research-rooms`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::client::{Klaracase, Request};
use crate::common::Credits;
use crate::error::Error;
use crate::open::response_struct;
use crate::params::{option_setters, require_text};
use crate::response::Response;

/// One connection between two sources in a research room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ResearchRoomConnection {
    /// One of the sources, as passed.
    pub from: String,
    /// Another source, as passed.
    pub to: String,
    /// Connection kind: cites, follows, departs_from, same_line, applies_norm or cites_norm.
    pub kind: String,
    /// Why the connection matters, from the closed vocabulary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
}

impl ResearchRoomConnection {
    /// Creates a new connection between two sources.
    #[must_use]
    pub fn new(from: impl Into<String>, to: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            kind: kind.into(),
            reason_code: None,
        }
    }

    /// Sets the optional reason code.
    #[must_use]
    pub fn reason_code(mut self, reason_code: impl Into<String>) -> Self {
        self.reason_code = Some(reason_code.into());
        self
    }
}

/// One group of sources in a research room, representing a line of case law.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ResearchRoomGroup {
    /// A short slug identifier.
    pub id: String,
    /// The leading member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead: Option<String>,
    /// Sources belonging to this group, as passed.
    pub members: Vec<String>,
}

impl ResearchRoomGroup {
    /// Creates a new research room group.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        members: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            id: id.into(),
            lead: None,
            members: members.into_iter().map(Into::into).collect(),
        }
    }

    /// Sets the optional lead member.
    #[must_use]
    pub fn lead(mut self, lead: impl Into<String>) -> Self {
        self.lead = Some(lead.into());
        self
    }
}

/// Parameters for creating a research room: `POST /research-rooms`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(::schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct CreateResearchRoomParams {
    /// The user's question the room answers, in their words (3-500 characters). It is the room's title.
    pub question: String,
    /// 1-40 sources of the room, decisions, norms and guidance texts, in the order to list them. At least one decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    /// Optional title the user typed for the room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// At most 120 connections you found meaningful. Each is checked against the citation graph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<ResearchRoomConnection>>,
    /// Optional: how the room orders its sources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Optional, at most 12: lines of case law.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<ResearchRoomGroup>>,
    /// "passed" (default): you pass the connections. "auto": klaracase selects the sources itself, where offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curate: Option<String>,
    /// false (default): a preview that stores and charges nothing. true: store the room, ONLY after the user said yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    /// Optional workspace project UUID to link this room to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
}

impl CreateResearchRoomParams {
    /// Parameters with only the required question set.
    #[must_use]
    pub fn new(question: impl Into<String>) -> Self {
        Self {
            question: question.into(),
            sources: None,
            name: None,
            connections: None,
            order: None,
            groups: None,
            curate: None,
            confirmed: None,
            project_id: None,
        }
    }

    option_setters! {
        direct {
            /// Sets the optional title for the room.
            text name,
            /// Sets the ordering of sources.
            text order,
            /// Sets the curation mode: "passed" or "auto".
            text curate,
            /// Whether to store and pay for the room (`true`) or preview only (`false`).
            plain(bool) confirmed,
            /// Sets the optional workspace project UUID to link this room to.
            text project_id,
        }
    }

    /// Sets or replaces the sources list.
    #[must_use]
    pub fn sources<I>(mut self, sources: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.sources = Some(sources.into_iter().map(Into::into).collect());
        self
    }

    /// Adds one source to the sources list.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.sources
            .get_or_insert_with(Vec::new)
            .push(source.into());
        self
    }

    /// Sets or replaces the connections list.
    #[must_use]
    pub fn connections<I>(mut self, connections: I) -> Self
    where
        I: IntoIterator<Item = ResearchRoomConnection>,
    {
        self.connections = Some(connections.into_iter().collect());
        self
    }

    /// Adds one connection to the connections list.
    #[must_use]
    pub fn connection(mut self, connection: ResearchRoomConnection) -> Self {
        self.connections
            .get_or_insert_with(Vec::new)
            .push(connection);
        self
    }

    /// Sets or replaces the groups list.
    #[must_use]
    pub fn groups<I>(mut self, groups: I) -> Self
    where
        I: IntoIterator<Item = ResearchRoomGroup>,
    {
        self.groups = Some(groups.into_iter().collect());
        self
    }

    /// Adds one group to the groups list.
    #[must_use]
    pub fn group(mut self, group: ResearchRoomGroup) -> Self {
        self.groups.get_or_insert_with(Vec::new).push(group);
        self
    }

    /// Validates parameters before sending the request.
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] if `question` or `project_id` (when set) is blank.
    pub fn validate(&self) -> Result<(), Error> {
        require_text("question", &self.question)?;
        if let Some(project_id) = &self.project_id {
            require_text("project_id", project_id)?;
        }
        Ok(())
    }

    pub(crate) fn to_body(&self) -> Value {
        serde_json::to_value(self).expect("plain parameter structs always serialize")
    }
}

response_struct! {
    /// Organization details in a research room response.
    ResearchRoomOrganization {
        /// Name of the organization.
        opt name: String,
    }
}

response_struct! {
    /// Counts of sources and connections in a research room.
    ResearchRoomCounts {
        /// Number of sources passed.
        opt sources_passed: u32,
        /// Number of decision sources.
        opt decisions: u32,
        /// Number of statute norm sources.
        opt norms: u32,
        /// Number of guidance sources.
        opt guidance: u32,
        /// Number of sources dropped.
        opt sources_dropped: u32,
        /// Number of connections passed.
        opt connections_passed: u32,
        /// Number of connections kept.
        opt connections_kept: u32,
        /// Number of connections dropped.
        opt connections_dropped: u32,
    }
}

response_struct! {
    /// Details of connections dropped during room construction.
    ResearchRoomDroppedConnection {
        /// Reason the connection was dropped (e.g. `not_in_graph`).
        opt reason: String,
        /// Count of dropped connections for this reason.
        opt count: u32,
    }
}

response_struct! {
    /// Organization plan allowance details for research rooms.
    ResearchRoomAllowance {
        /// Number of rooms included in the plan.
        opt included: u32,
        /// Number of included rooms used.
        opt used: u32,
        /// Number of included rooms remaining.
        opt left: u32,
        /// Allowance renewal period (e.g. `credit_period`).
        opt period: String,
        /// Cost in credits for the next room.
        opt next_room_credits: u32,
        /// Price in credits after allowance is exhausted.
        opt price_after: u32,
    }
}

response_struct! {
    /// Pricing quote details for a research room preview.
    ResearchRoomPrice {
        /// Credits required to store this room.
        opt credits: u32,
        /// Whether the room is covered by the plan allowance.
        opt covered_by_plan: bool,
        /// Whether the room is already held by the organization.
        opt already_held: bool,
        /// Whether reading sources of this room is included without extra cost.
        opt sources_included: bool,
        /// Plan allowance details.
        opt allowance: ResearchRoomAllowance,
        /// Explanatory statement regarding the price.
        opt says: String,
    }
}

response_struct! {
    /// The response of [`ResearchRooms::create`], covering both preview and stored shapes.
    ResearchRoom {
        /// Room status: "preview", "ready", "building", "declined", or "failed".
        opt status: String,
        /// The room id when stored.
        opt room_id: String,
        /// Link to the room in the Klaracase web application.
        opt room_url: String,
        /// Whether the room was newly created.
        opt created: bool,
        /// The organization this room was created or previewed for.
        opt organization: ResearchRoomOrganization,
        /// The user's question.
        opt question: String,
        /// The optional name.
        opt name: String,
        /// Source and connection counts.
        opt counts: ResearchRoomCounts,
        /// Connections dropped because the graph did not hold them.
        list dropped_connections: ResearchRoomDroppedConnection,
        /// Sources that could not be resolved.
        list unknown_sources: String,
        /// Sources that resolved but cannot sit in a room (e.g. parliamentary papers).
        list not_room_sources: String,
        /// Pricing quote (present in preview).
        opt price: ResearchRoomPrice,
        /// How the room was paid ("nothing", "plan_allowance", "credits", "already_held").
        opt paid_with: String,
        /// Remaining plan allowance after storing.
        opt allowance: ResearchRoomAllowance,
        /// Failure message if the build failed.
        opt failure: String,
        /// Advice on next step.
        opt next_step: String,
        /// The API version of the answer.
        opt api_version: String,
        /// Link to the changelog.
        opt changelog_url: String,
        /// Credits accounting.
        opt credits: Credits,
    }
}

/// The research room operations. Get it with [`Klaracase::research_rooms`].
#[derive(Debug, Clone, Copy)]
pub struct ResearchRooms<'a> {
    client: &'a Klaracase,
}

impl Klaracase {
    /// The research room operations.
    #[must_use]
    pub fn research_rooms(&self) -> ResearchRooms<'_> {
        ResearchRooms { client: self }
    }
}

impl ResearchRooms<'_> {
    /// Creates or previews a research room: `POST /research-rooms`.
    ///
    /// Send with `confirmed: false` (or default) for a preview that stores and charges nothing.
    /// Send with `confirmed: true` to store the room after confirmation.
    ///
    /// ```no_run
    /// use klaracase::{CreateResearchRoomParams, Klaracase};
    ///
    /// # async fn run(client: Klaracase) -> Result<(), klaracase::Error> {
    /// let params = CreateResearchRoomParams::new("Wann darf der Vermieter wegen Eigenbedarfs kündigen?");
    /// let preview = client.research_rooms().create(params).await?;
    /// println!("Room status: {:?}", preview.status);
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ClientValidation`] if the question is empty, or any API [`Error`].
    pub async fn create(
        &self,
        params: CreateResearchRoomParams,
    ) -> Result<Response<ResearchRoom>, Error> {
        self.client.checked(params.validate())?;
        let body = params.to_body();
        self.client
            .execute(Request::post_json("/research-rooms", &body))
            .await
    }
}
