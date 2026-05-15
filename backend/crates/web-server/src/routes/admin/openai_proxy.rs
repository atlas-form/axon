use axum::{
    Router,
    middleware::from_fn,
    routing::{delete, get, patch, post},
};
use toolcraft_axum_kit::middleware::auth_mw::auth;
use toolcraft_jwt::VerifyJwt;

use crate::handlers::openai_proxy::{
    create_authorize_url, delete_account, exchange_code, list_accounts, refresh_account,
    test_account, update_account,
};

pub fn openai_proxy_admin_routes() -> Router {
    Router::new()
        .route("/oauth/authorize-url", post(create_authorize_url))
        .route("/oauth/exchange", post(exchange_code))
        .route("/accounts", get(list_accounts))
        .route("/accounts/{id}", patch(update_account))
        .route("/accounts/{id}", delete(delete_account))
        .route("/accounts/{id}/refresh", post(refresh_account))
        .route("/accounts/{id}/test", post(test_account))
        .route_layer(from_fn(auth::<VerifyJwt>))
}
