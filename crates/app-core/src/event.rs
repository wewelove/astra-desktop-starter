use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    ApplicationReady,
    LocaleChanged(String),
    ThemeChanged(String),
    ShutdownRequested,
}

#[derive(Debug, Default, Clone)]
pub struct EventBus {
    subscribers: Arc<Mutex<Vec<Box<dyn Fn(AppEvent) + Send + Sync>>>>,
}

#[derive(Debug, Error)]
pub enum EventError {
    #[error("event subscriber lock is poisoned")]
    Poisoned,
}

impl EventBus {
    pub fn subscribe(&self, callback: impl Fn(AppEvent) + Send + Sync + 'static) -> Result<(), EventError> {
        self.subscribers.lock().map_err(|_| EventError::Poisoned)?.push(Box::new(callback));
        Ok(())
    }

    pub fn publish(&self, event: AppEvent) -> Result<(), EventError> {
        let subscribers = self.subscribers.lock().map_err(|_| EventError::Poisoned)?;
        for callback in subscribers.iter() {
            callback(event.clone());
        }
        Ok(())
    }
}
