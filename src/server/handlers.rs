use std::{convert::Infallible, time::Instant};

use axum::{
    extract::State,
    response::{
        sse::{Event, Sse},
        IntoResponse,
    },
    Json,
};
use chrono::Utc;
use futures_util::StreamExt;
use serde_json::json;
use uuid::Uuid;

use crate::{
    errors::{Result, SparkError},
    openai::types::{
        ChatChoice, ChatCompletionChunk, ChatCompletionRequest, ChatCompletionResponse, ChatDelta,
        ChatChunkChoice, ChatMessage, CompletionChoice, CompletionRequest, CompletionResponse,
        ModelData, ModelList,
    },
    runtime,
    server::app_state::AppState,
    telemetry,
};

pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "backend": state.backend.name(),
        "default_model": state.config.runtime.default_model
    }))
}

pub async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "runtime": state.metrics.snapshot(),
        "memory": runtime::memory::snapshot(),
        "nvml": telemetry::nvml::snapshot()
    }))
}

pub async fn models(State(state): State<AppState>) -> impl IntoResponse {
    let data = state
        .registry
        .list()
        .into_iter()
        .map(|model| ModelData {
            id: model.model.id,
            object: "model".to_string(),
            owned_by: "local".to_string(),
        })
        .collect();
    Json(ModelList {
        object: "list".to_string(),
        data,
    })
}

pub async fn chat_completions(
    State(state): State<AppState>,
    Json(request): Json<ChatCompletionRequest>,
) -> Result<axum::response::Response> {
    validate_model(&state, &request.model)?;
    validate_context(&state, request.max_tokens)?;
    if request.stream {
        let id = format!("chatcmpl-{}", Uuid::new_v4());
        let model = request.model.clone();
        let created = Utc::now().timestamp();
        let stream = state.backend.stream_chat(request).await?.map(move |chunk| {
            let chunk = chunk?;
            let payload = ChatCompletionChunk {
                id: id.clone(),
                object: "chat.completion.chunk".to_string(),
                created,
                model: model.clone(),
                choices: vec![ChatChunkChoice {
                    index: 0,
                    delta: ChatDelta {
                        role: None,
                        content: Some(chunk),
                    },
                    finish_reason: None,
                }],
            };
            serde_json::to_string(&payload)
                .map(|data| Event::default().data(data))
                .map_err(SparkError::from)
        });
        let done = futures_util::stream::once(async { Ok(Event::default().data("[DONE]")) });
        let events = stream.chain(done).map(|event: Result<Event>| -> std::result::Result<Event, Infallible> {
            Ok(event.unwrap_or_else(|err| Event::default().data(format!(
                "{{\"error\":{{\"code\":\"{}\",\"message\":\"{}\"}}}}",
                err.code(),
                err
            ))))
        });
        return Ok(Sse::new(events).into_response());
    }

    let started = Instant::now();
    let completion = state.backend.chat(request.clone()).await?;
    state.metrics.record(
        completion.usage.prompt_tokens,
        completion.usage.completion_tokens,
        started.elapsed().as_millis() as u64,
    );
    Ok(Json(ChatCompletionResponse {
        id: format!("chatcmpl-{}", Uuid::new_v4()),
        object: "chat.completion".to_string(),
        created: Utc::now().timestamp(),
        model: request.model,
        choices: vec![ChatChoice {
            index: 0,
            message: ChatMessage {
                role: "assistant".to_string(),
                content: completion.text,
            },
            finish_reason: "stop".to_string(),
        }],
        usage: completion.usage,
    })
    .into_response())
}

pub async fn completions(
    State(state): State<AppState>,
    Json(request): Json<CompletionRequest>,
) -> Result<axum::response::Response> {
    validate_model(&state, &request.model)?;
    validate_context(&state, request.max_tokens)?;
    let started = Instant::now();
    let completion = state.backend.complete(request.clone()).await?;
    state.metrics.record(
        completion.usage.prompt_tokens,
        completion.usage.completion_tokens,
        started.elapsed().as_millis() as u64,
    );
    Ok(Json(CompletionResponse {
        id: format!("cmpl-{}", Uuid::new_v4()),
        object: "text_completion".to_string(),
        created: Utc::now().timestamp(),
        model: request.model,
        choices: vec![CompletionChoice {
            index: 0,
            text: completion.text,
            finish_reason: "stop".to_string(),
        }],
        usage: completion.usage,
    })
    .into_response())
}

fn validate_model(state: &AppState, model: &str) -> Result<()> {
    if state.registry.get(model).is_some() || state.registry.list().is_empty() {
        Ok(())
    } else {
        Err(SparkError::ModelNotFound(model.to_string()))
    }
}

fn validate_context(state: &AppState, max_tokens: Option<u32>) -> Result<()> {
    let max_tokens = max_tokens.unwrap_or(state.config.runtime.max_tokens);
    if max_tokens > state.config.runtime.context_size {
        return Err(SparkError::ContextTooLarge(format!(
            "max_tokens {} exceeds context size {}",
            max_tokens, state.config.runtime.context_size
        )));
    }
    Ok(())
}
