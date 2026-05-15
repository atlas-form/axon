use std::time::Instant;

use axum::{
    Extension, Json,
    body::Body,
    extract::{Path, Request},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use serde_json::json;
use service::api::openai_proxy::{OpenAiOAuthConfig, OpenAiProxyApi};
use toolcraft_axum_kit::{IntoCommonResponse, ResponseResult, middleware::auth_mw::AuthUser};
use validator::Validate;

use crate::{
    dto::openai_proxy::*,
    error::{Error, from_biz_error},
    statics::{
        db_manager::get_admin_ctx,
        openai_proxy::{get_openai_proxy_cfg, get_openai_proxy_client},
    },
};

pub async fn create_authorize_url(
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<CreateOpenAiAuthorizeUrlRequest>,
) -> ResponseResult<OpenAiAuthorizeUrlResponse> {
    req.validate().map_err(Error::from)?;
    let api = proxy_api();
    let resp = api
        .create_authorize_url(
            service::dto::openai_proxy::CreateOpenAiAuthorizeUrlRequest {
                redirect_uri: req.redirect_uri,
                created_by: auth_user.user_id,
            },
        )
        .await
        .map_err(from_biz_error)?;

    Ok(OpenAiAuthorizeUrlResponse {
        session_id: resp.session_id,
        state: resp.state,
        auth_url: resp.auth_url,
    }
    .into_common_response()
    .to_json())
}

pub async fn exchange_code(
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<ExchangeOpenAiCodeRequest>,
) -> ResponseResult<OpenAiAccountResponse> {
    req.validate().map_err(Error::from)?;
    let api = proxy_api();
    let resp = api
        .exchange_code(service::dto::openai_proxy::ExchangeOpenAiCodeRequest {
            session_id: req.session_id,
            code: req.code,
            state: req.state,
            name: req.name,
            current_user_id: auth_user.user_id,
        })
        .await
        .map_err(from_biz_error)?;

    Ok(map_account(resp).into_common_response().to_json())
}

pub async fn list_accounts(
    Extension(_auth_user): Extension<AuthUser>,
) -> ResponseResult<Vec<OpenAiAccountResponse>> {
    let api = proxy_api();
    let accounts = api
        .list_accounts()
        .await
        .map_err(from_biz_error)?
        .into_iter()
        .map(map_account)
        .collect::<Vec<_>>();

    Ok(accounts.into_common_response().to_json())
}

pub async fn update_account(
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateOpenAiAccountRequest>,
) -> ResponseResult<OpenAiAccountResponse> {
    req.validate().map_err(Error::from)?;
    let api = proxy_api();
    let resp = api
        .update_account(service::dto::openai_proxy::UpdateOpenAiAccountRequest {
            id,
            name: req.name,
            status: req.status.map(|status| match status {
                OpenAiAccountStatus::Enabled => {
                    service::dto::openai_proxy::OpenAiAccountStatusUpdate::Enabled
                }
                OpenAiAccountStatus::Disabled => {
                    service::dto::openai_proxy::OpenAiAccountStatusUpdate::Disabled
                }
                OpenAiAccountStatus::RefreshFailed => {
                    service::dto::openai_proxy::OpenAiAccountStatusUpdate::Disabled
                }
            }),
            current_user_id: auth_user.user_id,
        })
        .await
        .map_err(from_biz_error)?;

    Ok(map_account(resp).into_common_response().to_json())
}

pub async fn delete_account(
    Extension(_auth_user): Extension<AuthUser>,
    Path(id): Path<i64>,
) -> ResponseResult<()> {
    let api = proxy_api();
    api.delete_account(id).await.map_err(from_biz_error)?;
    Ok(().into_common_response().to_json())
}

pub async fn refresh_account(
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<i64>,
) -> ResponseResult<OpenAiAccountResponse> {
    let api = proxy_api();
    let resp = api
        .refresh_account(service::dto::openai_proxy::RefreshOpenAiAccountRequest {
            id,
            current_user_id: auth_user.user_id,
        })
        .await
        .map_err(from_biz_error)?;

    Ok(map_account(resp).into_common_response().to_json())
}

pub async fn test_account(
    Extension(_auth_user): Extension<AuthUser>,
    Path(id): Path<i64>,
    Json(req): Json<TestOpenAiAccountRequest>,
) -> ResponseResult<TestOpenAiAccountResponse> {
    req.validate().map_err(Error::from)?;
    let api = proxy_api();
    let account = api.get_fresh_account(id).await.map_err(from_biz_error)?;
    let account_id = account.id;
    let model = req.model.trim().to_owned();
    let prompt = req
        .prompt
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            if is_openai_image_model(&model) {
                "Generate a simple blue paper plane icon on a clean white background."
            } else {
                "hi"
            }
        });
    let cfg = get_openai_proxy_cfg();
    let url = format!(
        "{}/backend-api/codex/responses",
        cfg.upstream_base_url.trim_end_matches('/')
    );
    let is_image_test = is_openai_image_model(&model);
    let payload = if is_image_test {
        build_openai_image_test_payload(&model, prompt)
    } else {
        build_openai_text_test_payload(&model, prompt)
    };

    let started = Instant::now();
    let mut upstream_req = get_openai_proxy_client()
        .post(url)
        .bearer_auth(&account.access_token)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "text/event-stream")
        .header(header::USER_AGENT, "codex_cli_rs/0.125.0")
        .json(&payload);
    if is_image_test {
        upstream_req = upstream_req
            .header("OpenAI-Beta", "responses=experimental")
            .header("originator", "opencode");
    } else {
        upstream_req = upstream_req
            .header("originator", "codex_cli_rs")
            .header("version", "0.125.0");
    }
    if let Some(chatgpt_account_id) = account.chatgpt_account_id.as_deref() {
        if !chatgpt_account_id.is_empty() {
            upstream_req = upstream_req.header("chatgpt-account-id", chatgpt_account_id);
        }
    }

    let upstream = upstream_req
        .send()
        .await
        .map_err(|err| Error::Custom(format!("OpenAI upstream request failed: {err}")))?;
    let status = upstream.status();
    let status_code = status.as_u16();
    let body = upstream
        .text()
        .await
        .map_err(|err| Error::Custom(format!("OpenAI upstream response read failed: {err}")))?;
    let latency_ms = started.elapsed().as_millis();

    if status.is_success() {
        let _ = api.mark_account_used(account_id).await;
        let images = if is_image_test {
            extract_openai_response_images(&body)
        } else {
            Vec::new()
        };
        let output = if is_image_test {
            extract_openai_image_revised_prompt(&body)
                .or_else(|| Some(format!("received {} image(s)", images.len())))
                .unwrap_or_else(|| body.clone())
        } else {
            extract_openai_response_text(&body).unwrap_or_else(|| body.clone())
        };
        Ok(TestOpenAiAccountResponse {
            success: true,
            model,
            output,
            images,
            status_code,
            latency_ms,
        }
        .into_common_response()
        .to_json())
    } else {
        if status == StatusCode::UNAUTHORIZED {
            let _ = api
                .mark_account_refresh_failed(account_id, "upstream returned 401".to_owned())
                .await;
        }
        Err(Error::Custom(format!("OpenAI upstream returned {status_code}: {body}")).into())
    }
}

fn is_openai_image_model(model: &str) -> bool {
    model.trim().to_ascii_lowercase().starts_with("gpt-image-")
}

fn build_openai_text_test_payload(model: &str, prompt: &str) -> serde_json::Value {
    json!({
        "model": model,
        "input": [{
            "role": "user",
            "content": [{
                "type": "input_text",
                "text": prompt
            }]
        }],
        "instructions": "You are a concise assistant. Reply with a short confirmation.",
        "store": false,
        "stream": true
    })
}

fn build_openai_image_test_payload(tool_model: &str, prompt: &str) -> serde_json::Value {
    json!({
        "instructions": "",
        "stream": true,
        "reasoning": {
            "effort": "medium",
            "summary": "auto"
        },
        "parallel_tool_calls": true,
        "include": ["reasoning.encrypted_content"],
        "model": "gpt-5.4-mini",
        "store": false,
        "tool_choice": {
            "type": "image_generation"
        },
        "input": [{
            "type": "message",
            "role": "user",
            "content": [{
                "type": "input_text",
                "text": prompt
            }]
        }],
        "tools": [{
            "type": "image_generation",
            "action": "generate",
            "model": tool_model
        }]
    })
}

pub async fn list_models(headers: HeaderMap) -> Response {
    if !proxy_authorized(&headers) {
        return openai_error(
            StatusCode::UNAUTHORIZED,
            "authentication_error",
            "Invalid proxy token",
        );
    }

    Json(OpenAiModelListResponse {
        object: "list",
        data: vec![
            model("gpt-5.3-codex"),
            model("gpt-5.3-codex-spark"),
            model("gpt-5.4"),
            model("gpt-5.4-mini"),
            model("gpt-5.5"),
            model("gpt-image-1"),
            model("gpt-image-1.5"),
            model("gpt-image-2"),
        ],
    })
    .into_response()
}

pub async fn proxy_codex_responses(headers: HeaderMap, req: Request<Body>) -> Response {
    proxy_to_upstream(headers, req, "/backend-api/codex/responses").await
}

pub async fn proxy_codex_responses_subpath(
    Path(subpath): Path<String>,
    headers: HeaderMap,
    req: Request<Body>,
) -> Response {
    proxy_to_upstream(
        headers,
        req,
        &format!("/backend-api/codex/responses/{subpath}"),
    )
    .await
}

pub async fn proxy_chat_completions(headers: HeaderMap, req: Request<Body>) -> Response {
    proxy_to_platform(headers, req, "/v1/chat/completions").await
}

async fn proxy_to_upstream(headers: HeaderMap, req: Request<Body>, path: &str) -> Response {
    let cfg = get_openai_proxy_cfg();
    let url = format!("{}{}", cfg.upstream_base_url.trim_end_matches('/'), path);
    proxy_request(headers, req, url).await
}

async fn proxy_to_platform(headers: HeaderMap, req: Request<Body>, path: &str) -> Response {
    let cfg = get_openai_proxy_cfg();
    let url = format!("{}{}", cfg.platform_base_url.trim_end_matches('/'), path);
    proxy_request(headers, req, url).await
}

async fn proxy_request(headers: HeaderMap, req: Request<Body>, url: String) -> Response {
    if !proxy_authorized(&headers) {
        return openai_error(
            StatusCode::UNAUTHORIZED,
            "authentication_error",
            "Invalid proxy token",
        );
    }

    let api = proxy_api();
    let account = match api.select_proxy_account().await {
        Ok(account) => account,
        Err(err) => {
            return openai_error(StatusCode::SERVICE_UNAVAILABLE, "api_error", err.message());
        }
    };
    let account_id = account.id;

    let method = req.method().clone();
    let body_bytes = match axum::body::to_bytes(req.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(err) => {
            return openai_error(
                StatusCode::BAD_REQUEST,
                "invalid_request_error",
                format!("Failed to read request body: {err}"),
            );
        }
    };

    let mut upstream_req = get_openai_proxy_client()
        .request(method, url)
        .bearer_auth(&account.access_token)
        .body(body_bytes);
    for (name, value) in filtered_upstream_headers(&headers) {
        upstream_req = upstream_req.header(name, value);
    }
    if !has_codex_user_agent(&headers) {
        upstream_req = upstream_req.header(header::USER_AGENT, "codex_cli_rs/0.125.0");
    }

    let upstream = match upstream_req.send().await {
        Ok(resp) => resp,
        Err(err) => {
            return openai_error(
                StatusCode::BAD_GATEWAY,
                "api_error",
                format!("OpenAI upstream request failed: {err}"),
            );
        }
    };

    let status = upstream.status();
    let response_headers = upstream.headers().clone();
    let stream = upstream
        .bytes_stream()
        .map(|chunk| chunk.map_err(std::io::Error::other));
    let body = Body::from_stream(stream);
    let mut response = Response::new(body);
    *response.status_mut() = status;
    copy_response_headers(&response_headers, response.headers_mut());

    if status.is_success() {
        let _ = api.mark_account_used(account_id).await;
    } else if status == StatusCode::UNAUTHORIZED {
        let _ = api
            .mark_account_refresh_failed(account_id, "upstream returned 401".to_owned())
            .await;
    }

    response
}

fn proxy_api() -> OpenAiProxyApi {
    let cfg = get_openai_proxy_cfg();
    OpenAiProxyApi::new(
        get_admin_ctx(),
        OpenAiOAuthConfig {
            authorize_url: cfg.oauth_authorize_url.clone(),
            token_url: cfg.oauth_token_url.clone(),
            client_id: cfg.oauth_client_id.clone(),
            redirect_uri: cfg.oauth_redirect_uri.clone(),
        },
    )
}

fn proxy_authorized(headers: &HeaderMap) -> bool {
    let expected = get_openai_proxy_cfg().access_token.as_str();
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|token| constant_time_eq(token.as_bytes(), expected.as_bytes()))
}

fn filtered_upstream_headers(headers: &HeaderMap) -> Vec<(HeaderName, HeaderValue)> {
    const ALLOWED: &[&str] = &[
        "accept",
        "accept-language",
        "content-type",
        "conversation_id",
        "openai-beta",
        "originator",
        "session_id",
        "x-codex-turn-state",
        "x-codex-turn-metadata",
    ];

    ALLOWED
        .iter()
        .filter_map(|name| {
            let header_name = HeaderName::from_static(name);
            headers
                .get(&header_name)
                .map(|value| (header_name, value.clone()))
        })
        .collect()
}

fn copy_response_headers(from: &HeaderMap, to: &mut HeaderMap) {
    const ALLOWED: &[&str] = &[
        "content-type",
        "openai-processing-ms",
        "x-request-id",
        "x-codex-turn-state",
        "x-codex-turn-metadata",
    ];

    for name in ALLOWED {
        let header_name = HeaderName::from_static(name);
        if let Some(value) = from.get(&header_name) {
            to.insert(header_name, value.clone());
        }
    }
}

fn has_codex_user_agent(headers: &HeaderMap) -> bool {
    headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|ua| ua.to_ascii_lowercase().contains("codex"))
}

fn extract_openai_response_text(body: &str) -> Option<String> {
    if let Some(text) = extract_openai_sse_text(body) {
        return Some(text);
    }

    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    if let Some(text) = value.get("output_text").and_then(|value| value.as_str()) {
        return Some(text.to_owned());
    }

    let output = value.get("output")?.as_array()?;
    let mut text = String::new();
    for item in output {
        let Some(content) = item.get("content").and_then(|value| value.as_array()) else {
            continue;
        };
        for part in content {
            if let Some(part_text) = part.get("text").and_then(|value| value.as_str()) {
                text.push_str(part_text);
            }
        }
    }

    if text.is_empty() { None } else { Some(text) }
}

fn extract_openai_sse_text(body: &str) -> Option<String> {
    let mut text = String::new();
    for_openai_sse_values(body, |value| {
        match value.get("type").and_then(|value| value.as_str()) {
            Some("response.output_text.delta") => {
                if let Some(delta) = value.get("delta").and_then(|value| value.as_str()) {
                    text.push_str(delta);
                }
            }
            _ => {
                if let Some(delta) = value.get("delta").and_then(|value| value.as_str()) {
                    text.push_str(delta);
                } else if let Some(item_text) = value.get("text").and_then(|value| value.as_str()) {
                    text.push_str(item_text);
                }
            }
        }
    });

    if text.is_empty() { None } else { Some(text) }
}

fn extract_openai_response_images(body: &str) -> Vec<TestOpenAiAccountImageResponse> {
    let mut images = Vec::new();
    for_openai_sse_values(body, |value| {
        if value.get("type").and_then(|value| value.as_str()) == Some("response.output_item.done") {
            if let Some(item) = value.get("item") {
                collect_openai_image_item(item, &mut images);
            }
        }
        if value.get("type").and_then(|value| value.as_str()) == Some("response.completed") {
            if let Some(output) = value
                .get("response")
                .and_then(|value| value.get("output"))
                .and_then(|value| value.as_array())
            {
                for item in output {
                    collect_openai_image_item(item, &mut images);
                }
            }
        }
    });
    images
}

fn collect_openai_image_item(
    item: &serde_json::Value,
    images: &mut Vec<TestOpenAiAccountImageResponse>,
) {
    if item.get("type").and_then(|value| value.as_str()) != Some("image_generation_call") {
        return;
    }
    let Some(result) = item.get("result").and_then(|value| value.as_str()) else {
        return;
    };
    if result.trim().is_empty() {
        return;
    }
    let output_format = item
        .get("output_format")
        .and_then(|value| value.as_str())
        .unwrap_or("png");
    let mime_type = openai_image_mime_type(output_format);
    let url = format!("data:{mime_type};base64,{result}");
    if !images.iter().any(|image| image.url == url) {
        images.push(TestOpenAiAccountImageResponse { url, mime_type });
    }
}

fn extract_openai_image_revised_prompt(body: &str) -> Option<String> {
    let mut prompt = None;
    for_openai_sse_values(body, |value| {
        let candidates = [
            value.get("item"),
            value
                .get("response")
                .and_then(|value| value.get("output"))
                .and_then(|value| value.as_array())
                .and_then(|items| items.first()),
        ];
        for item in candidates.into_iter().flatten() {
            if item.get("type").and_then(|value| value.as_str()) == Some("image_generation_call") {
                if let Some(value) = item.get("revised_prompt").and_then(|value| value.as_str()) {
                    if !value.trim().is_empty() {
                        prompt = Some(value.to_owned());
                    }
                }
            }
        }
    });
    prompt
}

fn for_openai_sse_values(body: &str, mut f: impl FnMut(&serde_json::Value)) {
    for line in body.lines().map(str::trim) {
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(data) {
            f(&value);
        }
    }
}

fn openai_image_mime_type(output_format: &str) -> String {
    match output_format.trim().to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg".to_owned(),
        "webp" => "image/webp".to_owned(),
        _ => "image/png".to_owned(),
    }
}

fn map_account(
    account: service::dto::openai_proxy::OpenAiAccountResponse,
) -> OpenAiAccountResponse {
    OpenAiAccountResponse {
        id: account.id,
        name: account.name,
        status: match account.status {
            service::dto::openai_proxy::OpenAiAccountStatus::Enabled => {
                OpenAiAccountStatus::Enabled
            }
            service::dto::openai_proxy::OpenAiAccountStatus::Disabled => {
                OpenAiAccountStatus::Disabled
            }
            service::dto::openai_proxy::OpenAiAccountStatus::RefreshFailed => {
                OpenAiAccountStatus::RefreshFailed
            }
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

fn model(id: &'static str) -> OpenAiModelResponse {
    OpenAiModelResponse {
        id,
        object: "model",
        owned_by: "openai",
    }
}

fn openai_error(
    status: StatusCode,
    error_type: &'static str,
    message: impl Into<String>,
) -> Response {
    (
        status,
        Json(json!({ "error": { "type": error_type, "message": message.into() } })),
    )
        .into_response()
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
