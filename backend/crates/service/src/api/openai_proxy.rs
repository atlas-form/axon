use std::time::Duration;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use db_core::{
    DbContext,
    error::{BIZ_INTERNAL_ERROR, BizError, BizResult},
};
use rand::RngCore;
use repo::table::{
    openai_accounts::{
        OpenAiAccount, OpenAiAccountService, OpenAiAccountStatus as RepoAccountStatus,
        OpenAiAccountType, UpdateOpenAiAccount, UpdateOpenAiAccountToken, UpsertOpenAiAccount,
    },
    openai_oauth_sessions::{CreateOpenAiOauthSession, OpenAiOauthSessionService},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use time::{Duration as TimeDuration, OffsetDateTime};
use url::Url;
use uuid::Uuid;

use crate::dto::openai_proxy::{
    CreateOpenAiAuthorizeUrlRequest, ExchangeOpenAiCodeRequest, OpenAiAccountResponse,
    OpenAiAccountStatus, OpenAiAccountStatusUpdate, OpenAiAuthorizeUrlResponse,
    RefreshOpenAiAccountRequest, UpdateOpenAiAccountRequest,
};

const DEFAULT_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
const DEFAULT_AUTHORIZE_URL: &str = "https://auth.openai.com/oauth/authorize";
const DEFAULT_TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
const DEFAULT_REDIRECT_URI: &str = "http://localhost:1455/auth/callback";
const DEFAULT_SCOPES: &str = "openid profile email offline_access";
const REFRESH_SCOPES: &str = "openid profile email";
const OAUTH_SESSION_TTL_MINUTES: i64 = 30;

#[derive(Debug, Clone)]
pub struct OpenAiOAuthConfig {
    pub authorize_url: String,
    pub token_url: String,
    pub client_id: String,
    pub redirect_uri: String,
}

impl Default for OpenAiOAuthConfig {
    fn default() -> Self {
        Self {
            authorize_url: DEFAULT_AUTHORIZE_URL.to_owned(),
            token_url: DEFAULT_TOKEN_URL.to_owned(),
            client_id: DEFAULT_CLIENT_ID.to_owned(),
            redirect_uri: DEFAULT_REDIRECT_URI.to_owned(),
        }
    }
}

pub struct OpenAiProxyApi {
    db: DbContext,
    account_svc: OpenAiAccountService,
    session_svc: OpenAiOauthSessionService,
    http: reqwest::Client,
    oauth: OpenAiOAuthConfig,
}

impl OpenAiProxyApi {
    pub fn new(db: DbContext, oauth: OpenAiOAuthConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            account_svc: OpenAiAccountService::new(db.clone()),
            session_svc: OpenAiOauthSessionService::new(db.clone()),
            db,
            http,
            oauth,
        }
    }

    pub async fn create_authorize_url(
        &self,
        req: CreateOpenAiAuthorizeUrlRequest,
    ) -> BizResult<OpenAiAuthorizeUrlResponse> {
        let created_by = parse_uuid(&req.created_by)?;
        let now = OffsetDateTime::now_utc();
        self.session_svc.delete_expired(now).await?;

        let state = random_hex(32);
        let session_id = random_hex(16);
        let code_verifier = random_hex(64);
        let code_challenge = pkce_challenge(&code_verifier);
        let redirect_uri = req
            .redirect_uri
            .filter(|uri| !uri.trim().is_empty())
            .unwrap_or_else(|| self.oauth.redirect_uri.clone());

        self.session_svc
            .create(CreateOpenAiOauthSession {
                session_id: session_id.clone(),
                state: state.clone(),
                code_verifier,
                client_id: self.oauth.client_id.clone(),
                redirect_uri: redirect_uri.clone(),
                created_by,
                expires_at: now + TimeDuration::minutes(OAUTH_SESSION_TTL_MINUTES),
            })
            .await?;

        Ok(OpenAiAuthorizeUrlResponse {
            session_id,
            state: state.clone(),
            auth_url: build_authorize_url(
                &self.oauth.authorize_url,
                &self.oauth.client_id,
                &redirect_uri,
                &state,
                &code_challenge,
            )?,
        })
    }

    pub async fn exchange_code(
        &self,
        req: ExchangeOpenAiCodeRequest,
    ) -> BizResult<OpenAiAccountResponse> {
        let current_user_id = parse_uuid(&req.current_user_id)?;
        let now = OffsetDateTime::now_utc();
        let session = self
            .session_svc
            .get_by_session_id(&req.session_id)
            .await?
            .ok_or_else(|| biz("oauth session not found or expired"))?;

        if session.consumed_at.is_some() || session.expires_at <= now {
            return Err(biz("oauth session not found or expired"));
        }
        if !constant_time_eq(req.state.as_bytes(), session.state.as_bytes()) {
            return Err(biz("invalid oauth state"));
        }

        let token = self
            .exchange_token(
                &req.code,
                &session.code_verifier,
                &session.redirect_uri,
                &session.client_id,
            )
            .await?;
        let token_info = token_info_from_response(token, &session.client_id);
        let name = req
            .name
            .filter(|value| !value.trim().is_empty())
            .or_else(|| token_info.email.clone())
            .or_else(|| token_info.chatgpt_account_id.clone())
            .unwrap_or_else(|| "OpenAI OAuth Account".to_owned());

        let tx = self.db.begin().await?;
        let result: BizResult<OpenAiAccount> = async {
            let session_svc = OpenAiOauthSessionService::new(tx.clone());
            let account_svc = OpenAiAccountService::new(tx.clone());

            let account = account_svc
                .upsert_by_chatgpt_account_id(UpsertOpenAiAccount {
                    name,
                    status: RepoAccountStatus::Enabled,
                    account_type: OpenAiAccountType::Oauth,
                    email: token_info.email,
                    openai_subject: token_info.openai_subject,
                    chatgpt_account_id: token_info.chatgpt_account_id,
                    chatgpt_user_id: token_info.chatgpt_user_id,
                    organization_id: token_info.organization_id,
                    plan_type: token_info.plan_type,
                    access_token: token_info.access_token,
                    refresh_token: token_info.refresh_token,
                    id_token: token_info.id_token,
                    token_type: token_info.token_type,
                    scope: token_info.scope,
                    client_id: session.client_id,
                    token_expires_at: token_info.expires_at,
                    created_by: current_user_id,
                    updated_by: Some(current_user_id),
                })
                .await?;

            session_svc.consume(session.id, now).await?;
            Ok(account)
        }
        .await;

        Ok(map_account(commit_or_rollback(tx, result).await?))
    }

    pub async fn list_accounts(&self) -> BizResult<Vec<OpenAiAccountResponse>> {
        Ok(self
            .account_svc
            .list_all()
            .await?
            .into_iter()
            .map(map_account)
            .collect())
    }

    pub async fn update_account(
        &self,
        req: UpdateOpenAiAccountRequest,
    ) -> BizResult<OpenAiAccountResponse> {
        let updated_by = parse_uuid(&req.current_user_id)?;
        let status = req.status.map(|status| match status {
            OpenAiAccountStatusUpdate::Enabled => RepoAccountStatus::Enabled,
            OpenAiAccountStatusUpdate::Disabled => RepoAccountStatus::Disabled,
        });
        Ok(map_account(
            self.account_svc
                .update(UpdateOpenAiAccount {
                    id: req.id,
                    name: req.name,
                    status,
                    updated_by: Some(updated_by),
                })
                .await?,
        ))
    }

    pub async fn delete_account(&self, id: i64) -> BizResult<()> {
        let rows = self.account_svc.delete_by_id(id).await?;
        if rows == 0 {
            return Err(biz("openai account not found"));
        }
        Ok(())
    }

    pub async fn refresh_account(
        &self,
        req: RefreshOpenAiAccountRequest,
    ) -> BizResult<OpenAiAccountResponse> {
        let updated_by = parse_uuid(&req.current_user_id)?;
        let account = self
            .account_svc
            .get_by_id(req.id)
            .await?
            .ok_or_else(|| biz("openai account not found"))?;
        let refreshed = self
            .refresh_account_tokens(account, Some(updated_by))
            .await?;
        Ok(map_account(refreshed))
    }

    pub async fn select_proxy_account(&self) -> BizResult<OpenAiAccount> {
        let account = self
            .account_svc
            .select_next_enabled()
            .await?
            .ok_or_else(|| biz("no enabled openai account"))?;
        self.ensure_fresh_account(account).await
    }

    pub async fn get_fresh_account(&self, id: i64) -> BizResult<OpenAiAccount> {
        let account = self
            .account_svc
            .get_by_id(id)
            .await?
            .ok_or_else(|| biz("openai account not found"))?;
        self.ensure_fresh_account(account).await
    }

    pub async fn mark_account_used(&self, id: i64) -> BizResult<()> {
        self.account_svc
            .mark_used(id, OffsetDateTime::now_utc())
            .await
    }

    pub async fn mark_account_refresh_failed(&self, id: i64, error: String) -> BizResult<()> {
        self.account_svc.mark_refresh_failed(id, error).await?;
        Ok(())
    }

    pub async fn ensure_fresh_account(&self, account: OpenAiAccount) -> BizResult<OpenAiAccount> {
        let now = OffsetDateTime::now_utc();
        if account.token_expires_at > now + TimeDuration::seconds(60) {
            return Ok(account);
        }
        self.refresh_account_tokens(account, None).await
    }

    async fn refresh_account_tokens(
        &self,
        account: OpenAiAccount,
        updated_by: Option<Uuid>,
    ) -> BizResult<OpenAiAccount> {
        let token = match self
            .refresh_token(&account.refresh_token, &account.client_id)
            .await
        {
            Ok(token) => token,
            Err(err) => {
                let _ = self
                    .account_svc
                    .mark_refresh_failed(account.id, err.message().to_owned())
                    .await;
                return Err(err);
            }
        };
        let token_info = token_info_from_response(token, &account.client_id);

        self.account_svc
            .update_token(
                account.id,
                UpdateOpenAiAccountToken {
                    id: account.id,
                    access_token: token_info.access_token,
                    refresh_token: if token_info.refresh_token.is_empty() {
                        account.refresh_token
                    } else {
                        token_info.refresh_token
                    },
                    id_token: token_info.id_token,
                    token_type: token_info.token_type,
                    scope: token_info.scope,
                    token_expires_at: token_info.expires_at,
                    email: token_info.email.or(account.email),
                    openai_subject: token_info.openai_subject.or(account.openai_subject),
                    chatgpt_account_id: token_info
                        .chatgpt_account_id
                        .or(account.chatgpt_account_id),
                    chatgpt_user_id: token_info.chatgpt_user_id.or(account.chatgpt_user_id),
                    organization_id: token_info.organization_id.or(account.organization_id),
                    plan_type: token_info.plan_type.or(account.plan_type),
                    updated_by,
                },
            )
            .await
    }

    async fn exchange_token(
        &self,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
        client_id: &str,
    ) -> BizResult<TokenResponse> {
        let params = [
            ("grant_type", "authorization_code"),
            ("client_id", client_id),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("code_verifier", code_verifier),
        ];
        self.post_token_form(&params).await
    }

    async fn refresh_token(
        &self,
        refresh_token: &str,
        client_id: &str,
    ) -> BizResult<TokenResponse> {
        let params = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id),
            ("scope", REFRESH_SCOPES),
        ];
        self.post_token_form(&params).await
    }

    async fn post_token_form(&self, params: &[(&str, &str)]) -> BizResult<TokenResponse> {
        let resp = self
            .http
            .post(&self.oauth.token_url)
            .form(params)
            .send()
            .await
            .map_err(|err| biz(format!("openai oauth request failed: {err}")))?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(biz(format!(
                "openai oauth token endpoint returned {status}: {body}"
            )));
        }
        resp.json::<TokenResponse>()
            .await
            .map_err(|err| biz(format!("decode openai oauth response failed: {err}")))
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    id_token: Option<String>,
    token_type: Option<String>,
    expires_in: Option<i64>,
    scope: Option<String>,
}

struct TokenInfo {
    access_token: String,
    refresh_token: String,
    id_token: Option<String>,
    token_type: Option<String>,
    scope: Option<String>,
    expires_at: OffsetDateTime,
    email: Option<String>,
    openai_subject: Option<String>,
    chatgpt_account_id: Option<String>,
    chatgpt_user_id: Option<String>,
    organization_id: Option<String>,
    plan_type: Option<String>,
}

fn token_info_from_response(token: TokenResponse, _client_id: &str) -> TokenInfo {
    let id_claims = token
        .id_token
        .as_deref()
        .and_then(decode_jwt_payload::<OpenAiTokenClaims>);
    let access_claims = decode_jwt_payload::<OpenAiTokenClaims>(&token.access_token);
    let auth_claims = id_claims
        .as_ref()
        .and_then(|claims| claims.openai_auth.as_ref())
        .or_else(|| {
            access_claims
                .as_ref()
                .and_then(|claims| claims.openai_auth.as_ref())
        });

    TokenInfo {
        access_token: token.access_token,
        refresh_token: token.refresh_token.unwrap_or_default(),
        id_token: token.id_token,
        token_type: token.token_type,
        scope: token.scope,
        expires_at: OffsetDateTime::now_utc()
            + TimeDuration::seconds(token.expires_in.unwrap_or(3600)),
        email: id_claims.as_ref().and_then(|claims| claims.email.clone()),
        openai_subject: id_claims.as_ref().and_then(|claims| claims.sub.clone()),
        chatgpt_account_id: auth_claims.and_then(|claims| claims.chatgpt_account_id.clone()),
        chatgpt_user_id: auth_claims.and_then(|claims| claims.chatgpt_user_id.clone()),
        organization_id: auth_claims.and_then(|claims| {
            claims
                .organization_id
                .clone()
                .or_else(|| claims.poid.clone())
        }),
        plan_type: auth_claims.and_then(|claims| claims.chatgpt_plan_type.clone()),
    }
}

#[derive(Debug, Deserialize)]
struct OpenAiTokenClaims {
    sub: Option<String>,
    email: Option<String>,
    #[serde(rename = "https://api.openai.com/auth")]
    openai_auth: Option<OpenAiAuthClaims>,
}

#[derive(Debug, Deserialize)]
struct OpenAiAuthClaims {
    chatgpt_account_id: Option<String>,
    chatgpt_user_id: Option<String>,
    chatgpt_plan_type: Option<String>,
    organization_id: Option<String>,
    poid: Option<String>,
}

fn decode_jwt_payload<T: for<'de> Deserialize<'de>>(token: &str) -> Option<T> {
    let payload = token.split('.').nth(1)?;
    let decoded = URL_SAFE_NO_PAD.decode(payload).ok()?;
    serde_json::from_slice(&decoded).ok()
}

fn build_authorize_url(
    authorize_url: &str,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
) -> BizResult<String> {
    let mut url = Url::parse(authorize_url)
        .map_err(|err| biz(format!("invalid openai authorize url: {err}")))?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("code_challenge", code_challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("codex_cli_simplified_flow", "true")
        .append_pair("id_token_add_organizations", "true")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", DEFAULT_SCOPES)
        .append_pair("state", state);
    Ok(url.to_string())
}

fn random_hex(byte_len: usize) -> String {
    let mut bytes = vec![0_u8; byte_len];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn pkce_challenge(verifier: &str) -> String {
    let hash = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(hash)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0_u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

fn parse_uuid(value: &str) -> BizResult<Uuid> {
    Uuid::parse_str(value).map_err(|err| biz(format!("invalid user id: {err}")))
}

fn map_account(account: OpenAiAccount) -> OpenAiAccountResponse {
    OpenAiAccountResponse {
        id: account.id,
        name: account.name,
        status: match account.status {
            RepoAccountStatus::Enabled => OpenAiAccountStatus::Enabled,
            RepoAccountStatus::Disabled => OpenAiAccountStatus::Disabled,
            RepoAccountStatus::RefreshFailed => OpenAiAccountStatus::RefreshFailed,
        },
        email: account.email,
        openai_subject: account.openai_subject,
        chatgpt_account_id: account.chatgpt_account_id,
        chatgpt_user_id: account.chatgpt_user_id,
        organization_id: account.organization_id,
        plan_type: account.plan_type,
        token_expires_at: account.token_expires_at,
        last_refresh_at: account.last_refresh_at,
        last_refresh_error: account.last_refresh_error,
        last_used_at: account.last_used_at,
        request_count: account.request_count,
        created_at: account.created_at,
        updated_at: account.updated_at,
    }
}

async fn commit_or_rollback<T>(tx: DbContext, result: BizResult<T>) -> BizResult<T> {
    match result {
        Ok(value) => {
            tx.commit().await?;
            Ok(value)
        }
        Err(err) => {
            tx.rollback().await?;
            Err(err)
        }
    }
}

fn biz(message: impl Into<String>) -> BizError {
    BizError::new(BIZ_INTERNAL_ERROR, message.into())
}
