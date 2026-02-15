use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::api::endpoint::Endpoint;

/// An eBird hotspot with location details and optional activity statistics.
#[expect(
    clippy::struct_field_names,
    reason = "field names match eBird API response keys"
)]
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Hotspot {
    #[serde(rename = "locId")]
    pub(crate) location_id: String,
    #[serde(rename = "locName")]
    pub(crate) name: String,
    #[serde(rename = "lat")]
    pub(crate) latitude: f64,
    #[serde(rename = "lng")]
    pub(crate) longitude: f64,
    #[serde(rename = "countryCode")]
    pub(crate) country_code: String,
    #[serde(rename = "countryName")]
    pub(crate) country_name: Option<String>,
    #[serde(rename = "subnational1Code")]
    pub(crate) subnational1_code: String,
    #[serde(rename = "subnational1Name")]
    pub(crate) subnational1_name: Option<String>,
    #[serde(rename = "subnational2Code")]
    pub(crate) subnational2_code: Option<String>,
    #[serde(rename = "subnational2Name")]
    pub(crate) subnational2_name: Option<String>,
    #[serde(rename = "isHotspot")]
    pub(crate) is_hotspot: Option<bool>,
    #[serde(rename = "hierarchicalName")]
    pub(crate) hierarchical_name: Option<String>,
    #[serde(rename = "latestObsDt")]
    pub(crate) latest_observation_date: Option<String>,
    #[serde(rename = "numSpeciesAllTime")]
    pub(crate) num_species_all_time: Option<u32>,
    #[serde(rename = "numChecklistsAllTime")]
    pub(crate) num_checklists_all_time: Option<u32>,
}

/// Request parameters for fetching hotspots in an eBird region.
#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct FetchRegionHotspotsRequest {
    #[serde(skip_serializing)]
    #[schemars(description = "eBird region code (e.g., US-NC)")]
    pub(crate) region_code: String,
    #[schemars(
        description = "Only fetch hotspots visited up to back days ago",
        range(min = 1, max = 30)
    )]
    pub(crate) back: Option<u32>,
}

impl Endpoint for FetchRegionHotspotsRequest {
    type Query = FetchRegionHotspotsRequest;
    type Response = Vec<Hotspot>;

    const METHOD: Method = Method::GET;

    fn path(&self) -> String {
        format!("ref/hotspot/{}", self.region_code)
    }

    fn query(&self) -> &Self::Query {
        self
    }

    fn format(&self) -> Option<&'static str> {
        Some("json")
    }
}

/// Request parameters for fetching hotspots near geographic coordinates.
#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct FetchNearbyHotspotsRequest {
    #[schemars(description = "Latitude")]
    pub(crate) lat: f64,
    #[schemars(description = "Longitude")]
    pub(crate) lng: f64,
    #[schemars(description = "Radius in kilometers", range(min = 0, max = 500))]
    pub(crate) dist: Option<f64>,
    #[schemars(
        description = "Only fetch hotspots visited up to back days ago",
        range(min = 1, max = 30)
    )]
    pub(crate) back: Option<u32>,
}

impl Endpoint for FetchNearbyHotspotsRequest {
    type Query = FetchNearbyHotspotsRequest;
    type Response = Vec<Hotspot>;

    const METHOD: Method = Method::GET;

    fn path(&self) -> String {
        "ref/hotspot/geo".into()
    }

    fn query(&self) -> &Self::Query {
        self
    }

    fn format(&self) -> Option<&'static str> {
        Some("json")
    }
}

/// Request parameters for fetching details of a specific hotspot.
#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct FetchHotspotInfoRequest {
    #[serde(skip_serializing)]
    #[schemars(description = "eBird hotspot location ID (e.g., L123456)")]
    pub(crate) loc_id: String,
}

impl Endpoint for FetchHotspotInfoRequest {
    type Query = FetchHotspotInfoRequest;
    type Response = Hotspot;

    const METHOD: Method = Method::GET;

    fn path(&self) -> String {
        format!("ref/hotspot/info/{}", self.loc_id)
    }

    fn query(&self) -> &Self::Query {
        self
    }

    fn format(&self) -> Option<&'static str> {
        Some("json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fetch_region_hotspots {
        use super::*;

        #[test]
        fn path_includes_region_code() {
            let req = FetchRegionHotspotsRequest {
                region_code: "US-NC".into(),
                back: None,
            };
            assert_eq!(req.path(), "ref/hotspot/US-NC");
        }

        #[test]
        fn path_with_different_region() {
            let req = FetchRegionHotspotsRequest {
                region_code: "US-CA".into(),
                back: Some(7),
            };
            assert_eq!(req.path(), "ref/hotspot/US-CA");
        }

        #[test]
        fn query_includes_back_parameter_when_present() {
            let req = FetchRegionHotspotsRequest {
                region_code: "US-NC".into(),
                back: Some(14),
            };
            let serialized = serde_json::to_value(req.query()).unwrap();
            assert_eq!(serialized["back"], 14);
        }

        #[test]
        fn format_returns_json() {
            let req = FetchRegionHotspotsRequest {
                region_code: "US-NC".into(),
                back: None,
            };
            assert_eq!(req.format(), Some("json"));
        }
    }

    mod fetch_nearby_hotspots {
        use super::*;

        #[test]
        fn path_is_constant() {
            let req = FetchNearbyHotspotsRequest {
                lat: 35.9132,
                lng: -79.0558,
                dist: None,
                back: None,
            };
            assert_eq!(req.path(), "ref/hotspot/geo");
        }

        #[test]
        fn query_includes_coordinates() {
            let req = FetchNearbyHotspotsRequest {
                lat: 35.9132,
                lng: -79.0558,
                dist: None,
                back: None,
            };
            let serialized = serde_json::to_value(req.query()).unwrap();
            assert_eq!(serialized["lat"], 35.9132);
            assert_eq!(serialized["lng"], -79.0558);
        }

        #[test]
        fn query_includes_optional_parameters() {
            let req = FetchNearbyHotspotsRequest {
                lat: 35.9132,
                lng: -79.0558,
                dist: Some(50.0),
                back: Some(7),
            };
            let serialized = serde_json::to_value(req.query()).unwrap();
            assert_eq!(serialized["dist"], 50.0);
            assert_eq!(serialized["back"], 7);
        }

        #[test]
        fn format_returns_json() {
            let req = FetchNearbyHotspotsRequest {
                lat: 35.9132,
                lng: -79.0558,
                dist: None,
                back: None,
            };
            assert_eq!(req.format(), Some("json"));
        }
    }

    mod fetch_hotspot_info {
        use super::*;

        #[test]
        fn path_includes_location_id() {
            let req = FetchHotspotInfoRequest {
                loc_id: "L123456".into(),
            };
            assert_eq!(req.path(), "ref/hotspot/info/L123456");
        }

        #[test]
        fn path_with_different_location() {
            let req = FetchHotspotInfoRequest {
                loc_id: "L789012".into(),
            };
            assert_eq!(req.path(), "ref/hotspot/info/L789012");
        }

        #[test]
        fn query_skips_loc_id_in_serialized_output() {
            let req = FetchHotspotInfoRequest {
                loc_id: "L123456".into(),
            };
            let serialized = serde_json::to_value(req.query()).unwrap();
            assert!(
                serialized.get("loc_id").is_none(),
                "loc_id should be skipped in serialized query output"
            );
        }

        #[test]
        fn format_returns_json() {
            let req = FetchHotspotInfoRequest {
                loc_id: "L123456".into(),
            };
            assert_eq!(req.format(), Some("json"));
        }
    }
}
