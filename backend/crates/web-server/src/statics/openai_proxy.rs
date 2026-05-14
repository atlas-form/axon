use std::sync::OnceLock;

use crate::{
    error::{Error, Result},
    settings::OpenAiProxyCfg,
};

static OPENAI_PROXY_CFG: OnceLock<OpenAiProxyCfg> = OnceLock::new();
static OPENAI_PROXY_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

pub fn init_openai_proxy(cfg: OpenAiProxyCfg) -> Result<()> {
    let timeout = std::time::Duration::from_secs(cfg.request_timeout_seconds);
    let client = reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|err| Error::Custom(format!("openai proxy client init failed: {err}")))?;
    OPENAI_PROXY_CLIENT
        .set(client)
        .map_err(|_| Error::Custom("OpenAI proxy client already initialized".to_owned()))?;
    OPENAI_PROXY_CFG
        .set(cfg)
        .map_err(|_| Error::Custom("OpenAI proxy config already initialized".to_owned()))?;
    Ok(())
}

pub fn get_openai_proxy_cfg() -> &'static OpenAiProxyCfg {
    OPENAI_PROXY_CFG
        .get()
        .expect("OpenAI proxy config not initialized")
}

pub fn get_openai_proxy_client() -> &'static reqwest::Client {
    OPENAI_PROXY_CLIENT
        .get()
        .expect("OpenAI proxy client not initialized")
}
