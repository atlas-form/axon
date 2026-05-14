use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiAuthorizeUrlResponse {
    pub session_id: String,
    pub state: String,
    pub auth_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateOpenAiAuthorizeUrlRequest {
    pub redirect_uri: Option<String>,
    pub created_by: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExchangeOpenAiCodeRequest {
    pub session_id: String,
    pub code: String,
    pub state: String,
    pub name: Option<String>,
    pub current_user_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiAccountStatus {
    Enabled,
    Disabled,
    RefreshFailed,
}

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOpenAiAccountRequest {
    pub id: i64,
    pub name: Option<String>,
    pub status: Option<OpenAiAccountStatusUpdate>,
    pub current_user_id: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiAccountStatusUpdate {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RefreshOpenAiAccountRequest {
    pub id: i64,
    pub current_user_id: String,
}
