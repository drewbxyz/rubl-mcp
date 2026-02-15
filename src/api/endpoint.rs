use reqwest::Method;
use serde::{Serialize, de::DeserializeOwned};

/// Defines how an API request is built and its response deserialized.
pub(crate) trait Endpoint {
    type Query: Serialize;
    type Response: DeserializeOwned;

    const METHOD: Method;

    fn path(&self) -> String;

    fn query(&self) -> &Self::Query;

    /// Some eBird endpoints default to CSV; return `Some("json")` to force JSON.
    fn format(&self) -> Option<&'static str> {
        None
    }
}
