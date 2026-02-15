use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::api::endpoint::Endpoint;

/// Geographic hierarchy level in the eBird region system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum RegionType {
    Country,
    Subnational1,
    Subnational2,
}

/// Request parameters for looking up eBird region metadata.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetRegionInfoRequest {
    #[serde(skip_serializing)]
    #[schemars(description = "eBird region code (e.g., US-NC)")]
    pub(crate) region_code: String,
}

impl Endpoint for GetRegionInfoRequest {
    type Query = ();
    type Response = RegionInfo;

    const METHOD: Method = Method::GET;

    fn path(&self) -> String {
        format!("ref/region/info/{}", self.region_code)
    }

    fn query(&self) -> &Self::Query {
        &()
    }
}

/// Request parameters for listing subregions under an eBird region.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetSubRegionsRequest {
    #[serde(skip_serializing)]
    #[schemars(description = "eBird region code (e.g., US-NC)")]
    pub(crate) region_code: String,
}

impl Endpoint for GetSubRegionsRequest {
    type Query = ();
    type Response = Vec<SubRegion>;

    const METHOD: Method = Method::GET;

    fn path(&self) -> String {
        format!("ref/region/list/subnational2/{}", self.region_code)
    }

    fn query(&self) -> &Self::Query {
        &()
    }
}

/// Geographic bounding box for a region (min/max longitude and latitude).
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Bounds {
    #[serde(rename = "minX")]
    pub(crate) min_x: f64,
    #[serde(rename = "maxX")]
    pub(crate) max_x: f64,
    #[serde(rename = "minY")]
    pub(crate) min_y: f64,
    #[serde(rename = "maxY")]
    pub(crate) max_y: f64,
}

/// Metadata for an eBird region, including its code, type, bounds, and optional parent.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct RegionInfo {
    pub(crate) bounds: Option<Bounds>,
    pub(crate) result: String,
    pub(crate) code: String,
    #[serde(rename = "type")]
    pub(crate) region_type: RegionType,
    pub(crate) parent: Option<Box<RegionInfo>>,
    pub(crate) longitude: f64,
    pub(crate) latitude: f64,
}

/// A child region within an eBird region hierarchy (e.g., a county within a state).
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SubRegion {
    pub(crate) code: String,
    pub(crate) name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    mod get_region_info {
        use super::*;

        #[test]
        fn path_includes_region_code() {
            let req = GetRegionInfoRequest {
                region_code: "US-NC".into(),
            };
            assert_eq!(req.path(), "ref/region/info/US-NC");
        }

        #[test]
        fn path_with_different_region() {
            let req = GetRegionInfoRequest {
                region_code: "US-CA".into(),
            };
            assert_eq!(req.path(), "ref/region/info/US-CA");
        }

        #[test]
        fn path_with_country_code() {
            let req = GetRegionInfoRequest {
                region_code: "US".into(),
            };
            assert_eq!(req.path(), "ref/region/info/US");
        }

        #[test]
        fn query_returns_empty_tuple() {
            let req = GetRegionInfoRequest {
                region_code: "US-NC".into(),
            };
            assert_eq!(req.query(), &());
        }
    }

    mod get_subregions {
        use super::*;

        #[test]
        fn path_includes_region_code() {
            let req = GetSubRegionsRequest {
                region_code: "US-NC".into(),
            };
            assert_eq!(req.path(), "ref/region/list/subnational2/US-NC");
        }

        #[test]
        fn path_with_different_region() {
            let req = GetSubRegionsRequest {
                region_code: "US-CA".into(),
            };
            assert_eq!(req.path(), "ref/region/list/subnational2/US-CA");
        }

        #[test]
        fn path_with_country_code() {
            let req = GetSubRegionsRequest {
                region_code: "US".into(),
            };
            assert_eq!(req.path(), "ref/region/list/subnational2/US");
        }

        #[test]
        fn query_returns_empty_tuple() {
            let req = GetSubRegionsRequest {
                region_code: "US-NC".into(),
            };
            assert_eq!(req.query(), &());
        }
    }

    mod region_type {
        use super::*;

        #[test]
        fn serializes_country_to_lowercase() {
            let serialized = serde_json::to_string(&RegionType::Country).unwrap();
            assert_eq!(serialized, "\"country\"");
        }

        #[test]
        fn serializes_subnational1_to_lowercase() {
            let serialized = serde_json::to_string(&RegionType::Subnational1).unwrap();
            assert_eq!(serialized, "\"subnational1\"");
        }

        #[test]
        fn serializes_subnational2_to_lowercase() {
            let serialized = serde_json::to_string(&RegionType::Subnational2).unwrap();
            assert_eq!(serialized, "\"subnational2\"");
        }

        #[test]
        fn deserializes_country_from_lowercase() {
            let country: RegionType = serde_json::from_str("\"country\"").unwrap();
            assert_eq!(country, RegionType::Country);
        }

        #[test]
        fn deserializes_subnational1_from_lowercase() {
            let subnational1: RegionType = serde_json::from_str("\"subnational1\"").unwrap();
            assert_eq!(subnational1, RegionType::Subnational1);
        }

        #[test]
        fn deserializes_subnational2_from_lowercase() {
            let subnational2: RegionType = serde_json::from_str("\"subnational2\"").unwrap();
            assert_eq!(subnational2, RegionType::Subnational2);
        }
    }
}
