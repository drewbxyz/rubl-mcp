use thiserror::Error;

/// Errors that can occur when communicating with the eBird API.
#[derive(Debug, Error)]
pub(crate) enum ApiError {
    /// HTTP error with response body (often contains helpful API error messages).
    #[error("eBird API returned {status}: {body}")]
    HttpError {
        status: reqwest::StatusCode,
        body: String,
    },

    /// The request could not be sent (DNS failure, timeout, connection refused).
    #[error("Network error: {0}")]
    Network(reqwest::Error),

    /// The API returned valid HTTP but the body did not match the expected schema.
    #[error("Failed to deserialize API response: {0}")]
    Deserialization(reqwest::Error),

    /// Query parameters could not be serialized before sending the request.
    #[error("Failed to serialize request parameters: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    mod display {
        use super::*;

        fn bad_request_display() -> String {
            format!(
                "{}",
                ApiError::HttpError {
                    status: StatusCode::BAD_REQUEST,
                    body: "Invalid region code".into(),
                }
            )
        }

        #[test]
        fn http_400_includes_status_code() {
            assert!(bad_request_display().contains("400"));
        }

        #[test]
        fn http_400_includes_body() {
            assert!(bad_request_display().contains("Invalid region code"));
        }

        fn not_found_display() -> String {
            format!(
                "{}",
                ApiError::HttpError {
                    status: StatusCode::NOT_FOUND,
                    body: "Region not found".into(),
                }
            )
        }

        #[test]
        fn http_404_includes_status_code() {
            assert!(not_found_display().contains("404"));
        }

        #[test]
        fn http_404_includes_body() {
            assert!(not_found_display().contains("Region not found"));
        }

        #[tokio::test]
        async fn network_error_includes_message() {
            let reqwest_error = reqwest::Client::new()
                .get("http://invalid-domain-that-does-not-exist-12345.com")
                .send()
                .await
                .unwrap_err();

            let error = ApiError::Network(reqwest_error);
            assert!(format!("{error}").contains("Network error"));
        }

        #[test]
        fn serialization_error_includes_message() {
            let json_error = serde_json::from_str::<serde_json::Value>("{invalid}").unwrap_err();
            let error = ApiError::Serialization(json_error);
            assert!(format!("{error}").contains("Failed to serialize request parameters"));
        }

        fn server_error_display() -> String {
            format!(
                "{}",
                ApiError::HttpError {
                    status: StatusCode::INTERNAL_SERVER_ERROR,
                    body: "Server error occurred".into(),
                }
            )
        }

        #[test]
        fn http_500_includes_status_code() {
            assert!(server_error_display().contains("500"));
        }

        #[test]
        fn http_500_includes_body() {
            assert!(server_error_display().contains("Server error occurred"));
        }
    }
}
