pub mod llamacpp;
pub mod mock;
pub mod process;

use async_trait::async_trait;
use futures_util::stream::BoxStream;

use crate::{
    errors::Result,
    openai::types::{ChatCompletionRequest, CompletionRequest, Usage},
};

#[derive(Debug, Clone)]
pub struct BackendCompletion {
    pub text: String,
    pub usage: Usage,
}

#[async_trait]
pub trait InferenceBackend: Send + Sync {
    fn name(&self) -> &'static str;
    async fn chat(&self, request: ChatCompletionRequest) -> Result<BackendCompletion>;
    async fn complete(&self, request: CompletionRequest) -> Result<BackendCompletion>;
    async fn stream_chat(&self, request: ChatCompletionRequest) -> Result<BoxStream<'static, Result<String>>>;
}
