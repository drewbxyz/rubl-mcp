use serde::{Serialize, de::DeserializeOwned};

/// Defines how an API request is built and its response deserialized.
///
/// All eBird API endpoints use GET; the HTTP method is fixed in [`ApiClient::send`].
pub(crate) trait Endpoint {
    type Query: Serialize;
    type Response: DeserializeOwned;

    /// Returns the URL path segment appended to the eBird API base URL.
    fn path(&self) -> String;

    /// Returns the query parameters to send with the request.
    fn query(&self) -> &Self::Query;

    /// Some eBird endpoints default to CSV; return `Some("json")` to force JSON.
    fn format(&self) -> Option<&'static str> {
        None
    }
}

/// Implements the [`Endpoint`] trait for a request type.
///
/// Encapsulates what varies per endpoint (path, response type, format) and
/// provides the invariant query/format wiring automatically.
///
/// # Variants
///
/// **Self-as-query** — the struct is serialized as query parameters:
/// ```ignore
/// impl_endpoint!(FetchRegionRecentRequest => Vec<Observation>,
///     |self| format!("data/obs/{}/recent", self.region_code));
/// ```
///
/// **Self-as-query with JSON format** — same, but forces `fmt=json`:
/// ```ignore
/// impl_endpoint!(FetchRegionHotspotsRequest => Vec<Hotspot>,
///     |self| format!("ref/hotspot/{}", self.region_code),
///     json);
/// ```
///
/// **No query** — all parameters live in the path, nothing is serialized:
/// ```ignore
/// impl_endpoint!(GetRegionInfoRequest => RegionInfo,
///     |self| format!("ref/region/info/{}", self.region_code),
///     no_query);
/// ```
macro_rules! impl_endpoint {
    // Self-as-query (fields serialized as query params, default format)
    ($ty:ty => $resp:ty, |$self:ident| $path:expr) => {
        impl $crate::api::endpoint::Endpoint for $ty {
            type Query = $ty;
            type Response = $resp;

            fn path(&$self) -> String { $path }
            fn query(&self) -> &Self::Query { self }
        }
    };

    // Self-as-query + force JSON format
    ($ty:ty => $resp:ty, |$self:ident| $path:expr, json) => {
        impl $crate::api::endpoint::Endpoint for $ty {
            type Query = $ty;
            type Response = $resp;

            fn path(&$self) -> String { $path }
            fn query(&self) -> &Self::Query { self }
            fn format(&self) -> Option<&'static str> { Some("json") }
        }
    };

    // No query params (everything is in the path)
    ($ty:ty => $resp:ty, |$self:ident| $path:expr, no_query) => {
        impl $crate::api::endpoint::Endpoint for $ty {
            type Query = ();
            type Response = $resp;

            fn path(&$self) -> String { $path }
            fn query(&self) -> &Self::Query { &() }
        }
    };
}

pub(crate) use impl_endpoint;
