use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiEvent {
    pub ts_ms: i64,
    pub level: String,
    pub kind: String,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Default)]
pub struct EventBuffer {
    cap: usize,
    inner: VecDeque<UiEvent>,
}

impl EventBuffer {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            inner: VecDeque::with_capacity(cap.min(2048)),
        }
    }

    pub fn push(&mut self, ev: UiEvent) {
        self.inner.push_back(ev);
        while self.inner.len() > self.cap {
            self.inner.pop_front();
        }
    }

    pub fn snapshot(&self) -> Vec<UiEvent> {
        self.inner.iter().cloned().collect()
    }
}

pub async fn push_event(buf: &RwLock<EventBuffer>, ev: UiEvent) {
    buf.write().await.push(ev);
}

