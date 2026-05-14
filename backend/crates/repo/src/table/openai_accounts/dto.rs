use db_core::error::{BIZ_INTERNAL_ERROR, BizError, BizResult};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiAccountStatus {
    Enabled,
    Disabled,
    RefreshFailed,
}

impl OpenAiAccountStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::RefreshFailed => "refresh_failed",
        }
    }
}

impl TryFrom<&str> for OpenAiAccountStatus {
    type Error = BizError;

    fn try_from(value: &str) -> BizResult<Self> {
        match value {
            "enabled" => Ok(Self::Enabled),
            "disabled" => Ok(Self::Disabled),
            "refresh_failed" => Ok(Self::RefreshFailed),
            _ => Err(BizError::new(
                BIZ_INTERNAL_ERROR,
                format!("invalid openai account status: {value}"),
            )),
        }
    }
}

impl TryFrom<String> for OpenAiAccountStatus {
    type Error = BizError;

    fn try_from(value: String) -> BizResult<Self> {
        Self::try_from(value.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiAccountType {
    Oauth,
}

impl OpenAiAccountType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Oauth => "oauth",
        }
    }
}

impl TryFrom<&str> for OpenAiAccountType {
    type Error = BizError;

    fn try_from(value: &str) -> BizResult<Self> {
        match value {
            "oauth" => Ok(Self::Oauth),
            _ => Err(BizError::new(
                BIZ_INTERNAL_ERROR,
                format!("invalid openai account type: {value}"),
            )),
        }
    }
}

impl TryFrom<String> for OpenAiAccountType {
    type Error = BizError;

    fn try_from(value: String) -> BizResult<Self> {
        Self::try_from(value.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiAccount {
    pub id: i64,
    pub name: String,
    pub status: OpenAiAccountStatus,
    pub account_type: OpenAiAccountType,
    pub email: Option<String>,
    pub openai_subject: Option<String>,
    pub chatgpt_account_id: Option<String>,
    pub chatgpt_user_id: Option<String>,
    pub organization_id: Option<String>,
    pub plan_type: Option<String>,
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: Option<String>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub client_id: String,
    pub token_expires_at: OffsetDateTime,
    pub last_refresh_at: Option<OffsetDateTime>,
    pub last_refresh_error: Option<String>,
    pub last_used_at: Option<OffsetDateTime>,
    pub request_count: i64,
    pub created_by: Uuid,
    pub updated_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertOpenAiAccount {
    pub name: String,
    pub status: OpenAiAccountStatus,
    pub account_type: OpenAiAccountType,
    pub email: Option<String>,
    pub openai_subject: Option<String>,
    pub chatgpt_account_id: Option<String>,
    pub chatgpt_user_id: Option<String>,
    pub organization_id: Option<String>,
    pub plan_type: Option<String>,
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: Option<String>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub client_id: String,
    pub token_expires_at: OffsetDateTime,
    pub created_by: Uuid,
    pub updated_by: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOpenAiAccount {
    pub id: i64,
    pub name: Option<String>,
    pub status: Option<OpenAiAccountStatus>,
    pub updated_by: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOpenAiAccountToken {
    pub id: i64,
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: Option<String>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub token_expires_at: OffsetDateTime,
    pub email: Option<String>,
    pub openai_subject: Option<String>,
    pub chatgpt_account_id: Option<String>,
    pub chatgpt_user_id: Option<String>,
    pub organization_id: Option<String>,
    pub plan_type: Option<String>,
    pub updated_by: Option<Uuid>,
}
