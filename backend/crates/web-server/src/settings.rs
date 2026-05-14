use db_core::DatabaseConfig;
use serde::Deserialize;
use toolcraft_config::load_settings;

use crate::error::Result;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub http: HttpCfg,
    pub jwt_verify: JwtVerifyRemoteCfg,
    pub db: Vec<DatabaseConfig>,
    #[serde(default)]
    pub llm: Vec<LlmCfg>,
    #[serde(default)]
    pub openai_proxy: OpenAiProxyCfg,
}

#[derive(Debug, Deserialize)]
pub struct HttpCfg {
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtVerifyRemoteCfg {
    pub url: String,
    pub header: String,
    pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmCfg {
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
    pub reasoning_effort: Option<String>,
    pub chat_completions_endpoint: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiProxyCfg {
    pub access_token: String,
    pub upstream_base_url: String,
    pub platform_base_url: String,
    pub oauth_authorize_url: String,
    pub oauth_token_url: String,
    pub oauth_client_id: String,
    pub oauth_redirect_uri: String,
    pub request_timeout_seconds: u64,
}

impl Default for OpenAiProxyCfg {
    fn default() -> Self {
        Self {
            access_token: "dev-proxy-token-change-me".to_owned(),
            upstream_base_url: "https://chatgpt.com".to_owned(),
            platform_base_url: "https://api.openai.com".to_owned(),
            oauth_authorize_url: "https://auth.openai.com/oauth/authorize".to_owned(),
            oauth_token_url: "https://auth.openai.com/oauth/token".to_owned(),
            oauth_client_id: "app_EMoamEEZ73f0CkXaXp7hrann".to_owned(),
            oauth_redirect_uri: "http://localhost:1455/auth/callback".to_owned(),
            request_timeout_seconds: 600,
        }
    }
}

impl Settings {
    pub fn load(config_path: &str) -> Result<Self> {
        let r = load_settings(config_path)?;
        Ok(r)
    }
}
