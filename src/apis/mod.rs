use std::error;
use std::fmt;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::header::{CONTENT_TYPE, HeaderMap, USER_AGENT};
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::de::{DeserializeOwned, Error as _};

pub mod configuration;
pub mod health_api;
pub mod images_api;
pub mod presets_api;
pub mod settings_api;
pub mod usage_api;

use configuration::Configuration;

/// An error response from the API.
#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: StatusCode,
    /// Response headers, e.g. `Retry-After` and `X-RateLimit-Reset` on a 429.
    pub headers: HeaderMap,
    /// The raw response body.
    pub content: String,
    /// The body parsed as the operation's typed error, if it parsed.
    pub entity: Option<T>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    /// A path parameter that cannot be sent: empty, `.` or `..`. The URL
    /// parser would drop or resolve such a segment and change the endpoint.
    InvalidPathSegment(String),
    ResponseError(ResponseContent<T>),
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::InvalidPathSegment(s) => ("request", format!("invalid path segment {s:?}")),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {module}: {e}")
    }
}

impl<T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::InvalidPathSegment(_) | Error::ResponseError(_) => return None,
        })
    }
}

impl<T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl<T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl<T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

/// Parses an error body into an operation's typed error, choosing the variant
/// by HTTP status.
pub(crate) trait FromErrorBody: Sized {
    fn from_error_body(status: StatusCode, body: &str) -> Option<Self>;
}

/// Declares an operation's error enum: one variant per documented status, plus
/// `UnknownValue` for any other status or a body that does not match.
macro_rules! api_error {
    ($(#[$meta:meta])* $name:ident { $($status:literal => $variant:ident($ty:ty)),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone)]
        pub enum $name {
            $($variant($ty),)*
            UnknownValue(serde_json::Value),
        }

        impl $crate::apis::FromErrorBody for $name {
            fn from_error_body(status: reqwest::StatusCode, body: &str) -> Option<Self> {
                #[allow(clippy::match_single_binding)]
                let typed = match status.as_u16() {
                    $($status => serde_json::from_str(body).ok().map(Self::$variant),)*
                    _ => None,
                };
                typed.or_else(|| serde_json::from_str(body).ok().map(Self::UnknownValue))
            }
        }
    };
}
pub(crate) use api_error;

/// Characters left as they are in a path segment: RFC 3986 unreserved.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Starts a request to `base_path` followed by `segments`, each one
/// percent-encoded as a single path segment.
///
/// Empty, `.` and `..` segments are refused: the URL parser drops or resolves
/// them, so `images/path/john/../../{id}` would become `images/{id}`.
pub(crate) fn request<E>(
    config: &Configuration,
    method: Method,
    segments: &[&str],
) -> Result<RequestBuilder, Error<E>> {
    let mut url = config.base_path.trim_end_matches('/').to_owned();
    for &segment in segments {
        if matches!(segment, "" | "." | "..") {
            return Err(Error::InvalidPathSegment(segment.to_owned()));
        }
        url.push('/');
        url.extend(utf8_percent_encode(segment, PATH_SEGMENT));
    }
    Ok(config.client.request(method, url))
}

/// Adds the user agent and bearer token, sends the request and parses a 2xx
/// JSON body as `R`, or any other status as `E`.
pub(crate) async fn send<R, E>(
    config: &Configuration,
    mut req: RequestBuilder,
) -> Result<R, Error<E>>
where
    R: DeserializeOwned,
    E: FromErrorBody,
{
    if let Some(user_agent) = &config.user_agent {
        req = req.header(USER_AGENT, user_agent);
    }
    if let Some(token) = &config.bearer_access_token {
        req = req.bearer_auth(token);
    }

    let resp = req.send().await?;
    let status = resp.status();

    if !status.is_success() {
        let headers = resp.headers().clone();
        let content = resp.text().await?;
        let entity = E::from_error_body(status, &content);
        return Err(Error::ResponseError(ResponseContent {
            status,
            headers,
            content,
            entity,
        }));
    }

    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    if !content_type.starts_with("application/") || !content_type.contains("json") {
        return Err(Error::Serde(serde_json::Error::custom(format!(
            "received `{content_type}` content type, expected JSON"
        ))));
    }
    serde_json::from_slice(&resp.bytes().await?).map_err(Error::from)
}
