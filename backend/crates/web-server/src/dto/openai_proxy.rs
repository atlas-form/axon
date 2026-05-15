use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateOpenAiAuthorizeUrlRequest {
    #[validate(length(min = 1, max = 512))]
    pub redirect_uri: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeOpenAiCodeRequest {
    #[validate(length(min = 1, max = 128))]
    pub session_id: String,
    #[validate(length(min = 1))]
    pub code: String,
    #[validate(length(min = 1, max = 128))]
    pub state: String,
    #[validate(length(min = 1, max = 128))]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiAccountStatus {
    Enabled,
    Disabled,
    RefreshFailed,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOpenAiAccountRequest {
    #[validate(length(min = 1, max = 128))]
    pub name: Option<String>,
    pub status: Option<OpenAiAccountStatus>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct TestOpenAiAccountRequest {
    #[validate(length(min = 1, max = 128))]
    pub model: String,
    #[validate(length(min = 1, max = 2000))]
    pub prompt: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiAuthorizeUrlResponse {
    pub session_id: String,
    pub state: String,
    pub auth_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiAccountResponse {
    pub id: i64,
    pub name: String,
    pub status: OpenAiAccountStatus,
    pub email: Option<String>,
    pub openai_subject: Option<String>,
    pub chatgpt_account_id: Option<String>,
    pub chatgpt_user_id: Option<String>,
    pub organization_id: Option<String>,
    pub plan_type: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub token_expires_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_refresh_at: Option<OffsetDateTime>,
    pub last_refresh_error: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
    pub request_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestOpenAiAccountResponse {
    pub success: bool,
    pub model: String,
    pub output: String,
    pub images: Vec<TestOpenAiAccountImageResponse>,
    pub status_code: u16,
    pub latency_ms: u128,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestOpenAiAccountImageResponse {
    pub url: String,
    pub mime_type: String,
}

#[derive(Debug, Serialize)]
pub struct OpenAiModelListResponse {
    pub object: &'static str,
    pub data: Vec<OpenAiModelResponse>,
}

#[derive(Debug, Serialize)]
pub struct OpenAiModelResponse {
    pub id: &'static str,
    pub object: &'static str,
    pub owned_by: &'static str,
}
