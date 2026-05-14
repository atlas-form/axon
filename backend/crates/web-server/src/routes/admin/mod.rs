mod access;
mod account;
mod openai_proxy;
mod rbac;

use axum::Router;

pub fn admin_routes() -> Router {
    rbac::admin_routes().nest("/openai", openai_proxy::openai_proxy_admin_routes())
}
