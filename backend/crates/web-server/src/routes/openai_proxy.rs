use axum::{
    Router,
    routing::{get, post},
};

use crate::handlers::openai_proxy::{
    list_models, proxy_chat_completions, proxy_codex_responses, proxy_codex_responses_subpath,
};

pub fn openai_proxy_routes() -> Router {
    Router::new()
        .route("/v1/models", get(list_models))
        .route("/v1/chat/completions", post(proxy_chat_completions))
        .route("/backend-api/codex/responses", post(proxy_codex_responses))
        .route(
            "/backend-api/codex/responses/{*subpath}",
            post(proxy_codex_responses_subpath),
        )
}
