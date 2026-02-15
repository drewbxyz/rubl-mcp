use reqwest::Method;
use serde::{Serialize, de::DeserializeOwned};

/// Defines how an API request is built and its response deserialized.
pub(crate) trait Endpoint {
    type Query: Serialize;
    type Response: DeserializeOwned;

    const METHOD: Method;

    /// Returns the URL path segment appended to the eBird API base URL.
    fn path(&self) -> String;

    /// Returns the query parameters to send with the request.
    fn query(&self) -> &Self::Query;

    /// Some eBird endpoints default to CSV; return `Some("json")` to force JSON.
    fn format(&self) -> Option<&'static str> {
        None
    }
}
