use async_trait::async_trait;
use futures_util::{stream, StreamExt};

use crate::{
    backend::{BackendCompletion, InferenceBackend},
    errors::Result,
    openai::types::{ChatCompletionRequest, CompletionRequest, Usage},
};

#[derive(Debug, Clone, Default)]
pub struct MockBackend;

#[async_trait]
impl InferenceBackend for MockBackend {
    fn name(&self) -> &'static str {
        "mock"
    }

    async fn chat(&self, request: ChatCompletionRequest) -> Result<BackendCompletion> {
        let prompt = request
            .messages
            .last()
            .map(|message| message.content.as_str())
            .unwrap_or("");
        Ok(BackendCompletion {
            text: format!("sparkllm mock response for: {}", prompt),
            usage: usage_for(prompt, 8),
        })
    }

    async fn complete(&self, request: CompletionRequest) -> Result<BackendCompletion> {
        Ok(BackendCompletion {
            text: format!("sparkllm mock completion for: {}", request.prompt),
            usage: usage_for(&request.prompt, 8),
        })
    }

    async fn stream_chat(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<futures_util::stream::BoxStream<'static, Result<String>>> {
        let prompt = request
            .messages
            .last()
            .map(|message| message.content.clone())
            .unwrap_or_default();
        let chunks = vec![
            Ok("sparkllm ".to_string()),
            Ok("mock ".to_string()),
            Ok(format!("response for: {}", prompt)),
        ];
        Ok(stream::iter(chunks).boxed())
    }
}

fn usage_for(prompt: &str, completion_tokens: u32) -> Usage {
    let prompt_tokens = prompt.split_whitespace().count() as u32;
    Usage {
        prompt_tokens,
        completion_tokens,
        total_tokens: prompt_tokens + completion_tokens,
    }
}
