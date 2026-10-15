use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;

const META_GRAPH_API: &str = "https://graph.facebook.com";

#[derive(Debug, Deserialize)]
struct DebugTokenResponse {
    data: DebugTokenData,
}

#[derive(Debug, Deserialize)]
pub struct DebugTokenData {
    #[serde(default)]
    is_valid: bool,

    #[serde(default)]
    app_id: Option<String>,

    #[serde(default)]
    user_id: Option<String>,

    #[serde(default)]
    expires_at: Option<i64>,

    #[serde(default)]
    data_access_expiration_time: Option<i64>,
}

pub struct MetaConnector {
    access_token: String,
    client: Client,
}

impl MetaConnector {
    pub fn new(access_token: String) -> Self {
        Self {
            access_token,
            client: Client::new(),
        }
    }

    pub fn name(&self) -> &'static str {
        "Meta Ads"
    }

    pub fn validate(&self) -> Result<DebugTokenData> {
        if self.access_token.trim().is_empty() {
            bail!("Meta access token is empty.");
        }

        let response = self
            .client
            .get(format!("{}/debug_token", META_GRAPH_API))
            .query(&[("input_token", self.access_token.as_str())])
            .query(&[("access_token", self.access_token.as_str())])
            .send()
            .context("Failed to contact Meta Graph API")?;

        let status = response.status();

        if !status.is_success() {
            let body = response
                .text()
                .unwrap_or_else(|_| "Unable to read Meta API response.".to_string());

            bail!(
                "Meta API rejected the token (HTTP {}): {}",
                status,
                sanitize_error(&body)
            );
        }

        let result: DebugTokenResponse = response
            .json()
            .context("Meta returned an unexpected token validation response")?;

        if !result.data.is_valid {
            bail!("Meta rejected the access token: token is invalid or expired.");
        }

        Ok(result.data)
    }

    pub fn is_connected(&self) -> bool {
        !self.access_token.trim().is_empty()
    }
}

fn sanitize_error(body: &str) -> String {
    body.replace('\n', " ")
        .replace('\r', " ")
        .chars()
        .take(500)
        .collect()
}