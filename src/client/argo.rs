use super::openai::*;
use super::*;

use anyhow::Result;
use serde::Deserialize;

const DEFAULT_API_BASE: &str = "https://apps.inside.anl.gov/argoapi/v1";

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ArgoConfig {
    pub name: Option<String>,
    pub user: Option<String>,
    pub base_url: Option<String>,
    #[serde(default)]
    pub models: Vec<ModelData>,
    pub patch: Option<RequestPatch>,
    pub extra: Option<ExtraConfig>,
}

impl ArgoClient {
    // Reads ARGO_USER env var, then falls back to config.user
    config_get_fn!(user, get_user);
    // Reads ARGO_BASE_URL env var, then falls back to config.base_url
    config_get_fn!(base_url, get_base_url);

    pub const PROMPTS: [PromptAction<'static>; 0] = [];
}

impl_client_trait!(
    ArgoClient,
    (
        prepare_chat_completions,
        openai_chat_completions,
        openai_chat_completions_streaming
    ),
    (noop_prepare_embeddings, noop_embeddings),
    (noop_prepare_rerank, noop_rerank),
);

fn prepare_chat_completions(
    self_: &ArgoClient,
    data: ChatCompletionsData,
) -> Result<RequestData> {
    let user = self_.get_user()?;
    let api_base = self_
        .get_base_url()
        .unwrap_or_else(|_| DEFAULT_API_BASE.to_string());

    let url = format!("{}/chat/completions", api_base.trim_end_matches('/'));
    let body = openai_build_chat_completions_body(data, &self_.model);

    let mut request_data = RequestData::new(url, body);
    request_data.bearer_auth(user);

    Ok(request_data)
}
