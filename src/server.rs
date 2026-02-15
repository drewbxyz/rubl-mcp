use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Content, ServerCapabilities, ServerInfo},
    tool, tool_handler, tool_router,
};

use crate::{
    api::client::ApiClient,
    api::error::ApiError,
    content::ToContent,
    logging,
    tools::hotspot::{
        FetchHotspotInfoRequest, FetchNearbyHotspotsRequest, FetchRegionHotspotsRequest,
    },
    tools::observations::{
        FetchGeoRecentRequest, FetchHistoricRequest, FetchNotableRecentRequest,
        FetchRegionRecentRequest, FetchSpeciesNearestRequest, FetchSpeciesRecentRequest,
    },
    tools::region::{GetRegionInfoRequest, GetSubRegionsRequest},
    tools::trip,
};

/// MCP server that exposes eBird API data as tool calls.
#[derive(Clone)]
pub(crate) struct RublClient {
    tool_router: ToolRouter<Self>,
    client: ApiClient,
}

/// Converts an `ApiError` to an appropriate MCP error.
///
/// Maps 4xx client errors to `invalid_params` and 5xx/network errors to
/// `internal_error`. Logs to stderr for MCP client debugging.
fn api_error_to_mcp(error: ApiError) -> McpError {
    // Log to stderr for debugging (will appear in MCP client logs)
    logging::error(format!("API error: {error}"));

    match error {
        ApiError::HttpError { status, body } => {
            if status.is_client_error() {
                // 4xx = client mistakes (bad region code, invalid params, etc.)
                McpError::invalid_params(
                    format!("eBird API request failed ({status}): {body}"),
                    None,
                )
            } else {
                McpError::internal_error(format!("eBird API server error ({status}): {body}"), None)
            }
        }
        ApiError::Network(e) => {
            McpError::internal_error(format!("Failed to connect to eBird API: {e}"), None)
        }
        ApiError::Deserialization(e) => {
            McpError::internal_error(format!("Failed to parse eBird API response: {e}"), None)
        }
        ApiError::Serialization(e) => {
            McpError::invalid_params(format!("Invalid request parameters: {e}"), None)
        }
    }
}

#[tool_router]
impl RublClient {
    pub(crate) fn new(api_key: String) -> Self {
        Self {
            tool_router: Self::tool_router(),
            client: ApiClient::new(api_key),
        }
    }

    async fn handle_request<E>(&self, req: E) -> Result<CallToolResult, McpError>
    where
        E: crate::api::endpoint::Endpoint,
        E::Response: ToContent,
    {
        let response = self
            .client
            .send(&req)
            .await
            .map_err(api_error_to_mcp)?
            .to_content()
            .map_err(|e| {
                logging::error(format!("Content conversion error: {e}"));
                McpError::internal_error(e.to_string(), None)
            })?;
        Ok(CallToolResult::success(vec![response]))
    }

    #[tool(
        description = "Fetch recently reported notable/rare bird sightings for an eBird region. Returns species, location, date, and count. Use for rarity alerts or recent notable observations.",
        annotations(title = "Rare birds", read_only_hint = true)
    )]
    async fn fetch_notable_recent(
        &self,
        Parameters(req): Parameters<FetchNotableRecentRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch recently reported bird sightings for an eBird region. Returns species, location, date, and count. Use for recent region activity or spotting trends.",
        annotations(title = "Region activity", read_only_hint = true)
    )]
    async fn fetch_region_recent(
        &self,
        Parameters(req): Parameters<FetchRegionRecentRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch recently reported bird sightings by geographic coordinates. Returns species, location, date, and count. Use for recent observations or spotting trends near a specific location.",
        annotations(title = "Geographic observations", read_only_hint = true)
    )]
    async fn fetch_geo_recent(
        &self,
        Parameters(req): Parameters<FetchGeoRecentRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch birding hotspots for an eBird region. Returns hotspot names, coordinates, and recent activity statistics. Use for finding birding locations or exploring birding areas.",
        annotations(title = "Region hotspots", read_only_hint = true)
    )]
    async fn fetch_region_hotspots(
        &self,
        Parameters(req): Parameters<FetchRegionHotspotsRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch nearby birding hotspots by geographic coordinates. Returns hotspot names, coordinates, and recent activity statistics. Use for finding nearby birding locations or exploring birding areas.",
        annotations(title = "Nearby hotspots", read_only_hint = true)
    )]
    async fn fetch_nearby_hotspots(
        &self,
        Parameters(req): Parameters<FetchNearbyHotspotsRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch information about a specific eBird hotspot by location ID. Returns hotspot name, coordinates, and recent activity statistics. Use for detailed hotspot information or spotting trends.",
        annotations(title = "Hotspot info", read_only_hint = true)
    )]
    async fn fetch_hotspot_info(
        &self,
        Parameters(req): Parameters<FetchHotspotInfoRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Look up eBird region metadata (name, type, bounds, parent). Use when you need to resolve or validate a region code (e.g. US-NC) or get geographic bounds.",
        annotations(title = "Region info", read_only_hint = true)
    )]
    async fn get_region_info(
        &self,
        Parameters(req): Parameters<GetRegionInfoRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "List subregions (states, counties, etc.) under an eBird region. Use to drill down from country to state to county or to enumerate areas within a region.",
        annotations(title = "Subregions", read_only_hint = true)
    )]
    async fn get_subregions(
        &self,
        Parameters(req): Parameters<GetSubRegionsRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch recent observations of a specific species in a region. Returns observations with location, date, and count. Use for tracking a specific bird species or finding recent sightings.",
        annotations(title = "Species observations", read_only_hint = true)
    )]
    async fn fetch_species_recent(
        &self,
        Parameters(req): Parameters<FetchSpeciesRecentRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Find nearest recent observations of a specific species by geographic coordinates. Returns observations with location, date, count, and distance. Use for finding where a species was recently seen nearby.",
        annotations(title = "Nearest species", read_only_hint = true)
    )]
    async fn fetch_species_nearest(
        &self,
        Parameters(req): Parameters<FetchSpeciesNearestRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Fetch historic observations on a specific date in a region. Returns observations from exactly that date. Use for exploring what was seen on a particular day in the past.",
        annotations(title = "Historic observations", read_only_hint = true)
    )]
    async fn fetch_historic(
        &self,
        Parameters(req): Parameters<FetchHistoricRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.handle_request(req).await
    }

    #[tool(
        description = "Get guidelines and best practices for planning birding trips/itineraries. Returns structured 
recommendations on optimal timing, location sequencing, breaks, pacing, and 
observation techniques. Use this tool when:
- Creating or optimizing a birding itinerary or trip plan
- The user is planning a birding adventure and needs guidance on how to structure it
- Helping a user maximize their birding experience (species count, efficiency, etc.)
- Planning multi-stop or multi-day birding trips
- Any request involving birding trip planning that would benefit from expert guidance 
  on best practices

Returns recommendations on: ideal start times, duration recommendations per location, 
optimal stop sequencing, break timing, observation methodology, and pacing strategies.",
        annotations(title = "Trip planning guide", read_only_hint = true)
    )]
    async fn get_trip_planning_guide(&self) -> Result<CallToolResult, McpError> {
        let guidelines = trip::get_trip_planning_guidelines();
        Ok(CallToolResult::success(vec![Content::text(guidelines)]))
    }
}

#[tool_handler]
impl ServerHandler for RublClient {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "eBird API tools: region hierarchy (get_region_info, list_subregions), notable sightings (fetch_rare), and nearby birding locations (get_nearby_hotspots). \
                 Region codes are like US, US-NC, US-NC-067. All tools are read-only."
                    .into(),
            ),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    mod api_error_to_mcp {
        use super::*;

        fn bad_request_error() -> McpError {
            api_error_to_mcp(ApiError::HttpError {
                status: StatusCode::BAD_REQUEST,
                body: "Invalid region code".into(),
            })
        }

        #[test]
        fn maps_400_message_includes_status_code() {
            assert!(bad_request_error().message.contains("400"));
        }

        #[test]
        fn maps_400_message_includes_body() {
            assert!(bad_request_error().message.contains("Invalid region code"));
        }

        fn not_found_error() -> McpError {
            api_error_to_mcp(ApiError::HttpError {
                status: StatusCode::NOT_FOUND,
                body: "Region not found".into(),
            })
        }

        #[test]
        fn maps_404_message_includes_status_code() {
            assert!(not_found_error().message.contains("404"));
        }

        #[test]
        fn maps_404_message_includes_body() {
            assert!(not_found_error().message.contains("Region not found"));
        }

        fn unprocessable_error() -> McpError {
            api_error_to_mcp(ApiError::HttpError {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                body: "Invalid parameters".into(),
            })
        }

        #[test]
        fn maps_422_message_includes_status_code() {
            assert!(unprocessable_error().message.contains("422"));
        }

        #[test]
        fn maps_422_message_includes_body() {
            assert!(unprocessable_error().message.contains("Invalid parameters"));
        }

        fn internal_server_error() -> McpError {
            api_error_to_mcp(ApiError::HttpError {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                body: "Server error".into(),
            })
        }

        #[test]
        fn maps_500_message_includes_status_code() {
            assert!(internal_server_error().message.contains("500"));
        }

        #[test]
        fn maps_500_message_includes_body() {
            assert!(internal_server_error().message.contains("Server error"));
        }

        fn service_unavailable_error() -> McpError {
            api_error_to_mcp(ApiError::HttpError {
                status: StatusCode::SERVICE_UNAVAILABLE,
                body: "Service unavailable".into(),
            })
        }

        #[test]
        fn maps_503_message_includes_status_code() {
            assert!(service_unavailable_error().message.contains("503"));
        }

        #[test]
        fn maps_503_message_includes_body() {
            assert!(service_unavailable_error().message.contains("Service unavailable"));
        }

        #[tokio::test]
        async fn network_error_becomes_internal_error() {
            let reqwest_error = reqwest::Client::new()
                .get("http://invalid-domain-that-does-not-exist-12345.com")
                .send()
                .await
                .unwrap_err();

            let error = ApiError::Network(reqwest_error);
            let mcp_error = api_error_to_mcp(error);
            assert!(mcp_error.message.contains("Failed to connect to eBird API"));
        }

        #[test]
        fn serialization_error_becomes_invalid_params() {
            let json_error = serde_json::from_str::<serde_json::Value>("{invalid}").unwrap_err();
            let error = ApiError::Serialization(json_error);
            let mcp_error = api_error_to_mcp(error);
            assert!(mcp_error.message.contains("Invalid request parameters"));
        }
    }
}
