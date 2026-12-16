use std::fmt;

/// Client settings shared by every API call.
#[derive(Clone)]
pub struct Configuration {
    /// API base URL, without a trailing path. Defaults to `https://api.img-src.io`.
    pub base_path: String,
    /// `User-Agent` header. Defaults to `img-src-rust/<crate version>`.
    pub user_agent: Option<String>,
    /// HTTP client used for every request; set your own for timeouts or proxies.
    pub client: reqwest::Client,
    /// API key with the `imgsrc_` prefix, sent as a bearer token.
    pub bearer_access_token: Option<String>,
}

/// Prints `bearer_access_token` as `"<redacted>"` so the API key never reaches logs.
impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Configuration")
            .field("base_path", &self.base_path)
            .field("user_agent", &self.user_agent)
            .field("client", &self.client)
            .field(
                "bearer_access_token",
                &self.bearer_access_token.as_ref().map(|_| "<redacted>"),
            )
            .finish()
    }
}

impl Configuration {
    pub fn new() -> Configuration {
        Configuration::default()
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Configuration {
            base_path: "https://api.img-src.io".to_owned(),
            user_agent: Some(concat!("img-src-rust/", env!("CARGO_PKG_VERSION")).to_owned()),
            client: reqwest::Client::new(),
            bearer_access_token: None,
        }
    }
}
