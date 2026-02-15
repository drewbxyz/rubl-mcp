use rmcp::model::Content;
use toon::encode as toon_encode;

/// Serializes a value to MCP-compatible text content via JSON.
pub(crate) trait ToContent {
    fn to_content(&self) -> Result<Content, serde_json::Error>;
}

impl<T: serde::Serialize> ToContent for T {
    fn to_content(&self) -> Result<Content, serde_json::Error> {
        let json = serde_json::to_value(self)?;
        Ok(Content::text(toon_encode(&json, None)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::hotspot::Hotspot;
    use crate::tools::observations::Observation;
    use crate::tools::region::{Bounds, RegionInfo, RegionType};
    use insta::assert_json_snapshot;

    mod observation_to_content {
        use super::*;

        fn all_fields() -> Observation {
            Observation {
                common_name: "Barn Swallow".into(),
                scientific_name: "Hirundo rustica".into(),
                location: "My Backyard".into(),
                observation_date: "2023-05-15 10:30".into(),
                count: Some(3),
                location_id: Some("L123456".into()),
                latitude: Some(35.9132),
                longitude: Some(-79.0558),
            }
        }

        fn missing_optional() -> Observation {
            Observation {
                common_name: "Barn Swallow".into(),
                scientific_name: "Hirundo rustica".into(),
                location: "My Backyard".into(),
                observation_date: "2023-05-15 10:30".into(),
                count: None,
                location_id: None,
                latitude: None,
                longitude: None,
            }
        }

        fn sample_vec() -> Vec<Observation> {
            vec![
                Observation {
                    common_name: "Barn Swallow".into(),
                    scientific_name: "Hirundo rustica".into(),
                    location: "Location 1".into(),
                    observation_date: "2023-05-15 10:30".into(),
                    count: Some(3),
                    location_id: None,
                    latitude: None,
                    longitude: None,
                },
                Observation {
                    common_name: "Eastern Bluebird".into(),
                    scientific_name: "Sialia sialis".into(),
                    location: "Location 2".into(),
                    observation_date: "2023-05-15 11:00".into(),
                    count: Some(1),
                    location_id: None,
                    latitude: None,
                    longitude: None,
                },
            ]
        }

        #[test]
        fn serializes_all_fields() {
            assert_json_snapshot!(all_fields());
        }

        #[test]
        fn converts_all_fields_to_content() {
            assert!(all_fields().to_content().is_ok());
        }

        #[test]
        fn serializes_missing_optional() {
            assert_json_snapshot!(missing_optional());
        }

        #[test]
        fn converts_missing_to_content() {
            assert!(missing_optional().to_content().is_ok());
        }

        #[test]
        fn serializes_vec() {
            assert_json_snapshot!(sample_vec());
        }

        #[test]
        fn converts_vec_to_content() {
            assert!(sample_vec().to_content().is_ok());
        }
    }

    mod hotspot_to_content {
        use super::*;

        fn all_fields() -> Hotspot {
            Hotspot {
                location_id: "L123456".into(),
                name: "Test Hotspot".into(),
                latitude: 35.9132,
                longitude: -79.0558,
                country_code: "US".into(),
                country_name: Some("United States".into()),
                subnational1_code: "US-NC".into(),
                subnational1_name: Some("North Carolina".into()),
                subnational2_code: Some("US-NC-067".into()),
                subnational2_name: Some("Durham".into()),
                is_hotspot: Some(true),
                hierarchical_name: Some("Test Hotspot, Durham, NC, US".into()),
                latest_observation_date: Some("2023-05-15".into()),
                num_species_all_time: Some(150),
                num_checklists_all_time: Some(500),
            }
        }

        fn missing_optional() -> Hotspot {
            Hotspot {
                location_id: "L123456".into(),
                name: "Test Hotspot".into(),
                latitude: 35.9132,
                longitude: -79.0558,
                country_code: "US".into(),
                country_name: None,
                subnational1_code: "US-NC".into(),
                subnational1_name: None,
                subnational2_code: None,
                subnational2_name: None,
                is_hotspot: None,
                hierarchical_name: None,
                latest_observation_date: None,
                num_species_all_time: None,
                num_checklists_all_time: None,
            }
        }

        #[test]
        fn serializes_all_fields() {
            assert_json_snapshot!(all_fields());
        }

        #[test]
        fn converts_all_fields_to_content() {
            assert!(all_fields().to_content().is_ok());
        }

        #[test]
        fn serializes_missing_optional() {
            assert_json_snapshot!(missing_optional());
        }

        #[test]
        fn converts_missing_to_content() {
            assert!(missing_optional().to_content().is_ok());
        }
    }

    mod region_to_content {
        use super::*;

        fn with_bounds() -> RegionInfo {
            RegionInfo {
                bounds: Some(Bounds {
                    min_x: -79.5,
                    max_x: -78.5,
                    min_y: 35.5,
                    max_y: 36.5,
                }),
                result: "North Carolina".into(),
                code: "US-NC".into(),
                region_type: RegionType::Subnational1,
                parent: None,
                longitude: -79.0,
                latitude: 36.0,
            }
        }

        fn without_bounds() -> RegionInfo {
            RegionInfo {
                bounds: None,
                result: "United States".into(),
                code: "US".into(),
                region_type: RegionType::Country,
                parent: None,
                longitude: -98.0,
                latitude: 39.0,
            }
        }

        fn with_parent() -> RegionInfo {
            RegionInfo {
                bounds: None,
                result: "North Carolina".into(),
                code: "US-NC".into(),
                region_type: RegionType::Subnational1,
                parent: Some(Box::new(RegionInfo {
                    bounds: None,
                    result: "United States".into(),
                    code: "US".into(),
                    region_type: RegionType::Country,
                    parent: None,
                    longitude: -98.0,
                    latitude: 39.0,
                })),
                longitude: -79.0,
                latitude: 36.0,
            }
        }

        #[test]
        fn serializes_with_bounds() {
            assert_json_snapshot!(with_bounds());
        }

        #[test]
        fn converts_with_bounds_to_content() {
            assert!(with_bounds().to_content().is_ok());
        }

        #[test]
        fn serializes_without_bounds() {
            assert_json_snapshot!(without_bounds());
        }

        #[test]
        fn converts_without_bounds_to_content() {
            assert!(without_bounds().to_content().is_ok());
        }

        #[test]
        fn serializes_with_parent() {
            assert_json_snapshot!(with_parent());
        }

        #[test]
        fn converts_with_parent_to_content() {
            assert!(with_parent().to_content().is_ok());
        }
    }
}
