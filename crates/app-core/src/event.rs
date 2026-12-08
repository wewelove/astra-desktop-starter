use std::fmt;
use std::sync::{Arc, Mutex};
use thiserror::Error;

/// A domain event emitted by the application core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    ApplicationReady,
    LocaleChanged(String),
    ThemeChanged(String),
    ShutdownRequested,
}

type Subscriber = Box<dyn Fn(AppEvent) + Send + Sync>;
type SubscriberList = Arc<Mutex<Vec<Subscriber>>>;

/// An in-process, thread-safe event bus for domain events.
///
/// Subscribers are boxed closures, so `Debug` reports only the number of
/// registered subscribers instead of attempting to print the closures.
#[derive(Default, Clone)]
pub struct EventBus {
    subscribers: SubscriberList,
}

impl fmt::Debug for EventBus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self
            .subscribers
            .lock()
            .map(|subscribers| subscribers.len())
            .unwrap_or(0);
        f.debug_struct("EventBus")
            .field("subscribers", &count)
            .finish()
    }
}

/// Errors raised when interacting with an [`EventBus`].
#[derive(Debug, Error)]
pub enum EventError {
    #[error("event subscriber lock is poisoned")]
    Poisoned,
}

impl EventBus {
    /// Registers a callback to receive all future published events.
    pub fn subscribe(
        &self,
        callback: impl Fn(AppEvent) + Send + Sync + 'static,
    ) -> Result<(), EventError> {
        self.subscribers
            .lock()
            .map_err(|_| EventError::Poisoned)?
            .push(Box::new(callback));
        Ok(())
    }

    /// Delivers `event` to every registered subscriber, in registration order.
    pub fn publish(&self, event: AppEvent) -> Result<(), EventError> {
        let subscribers = self.subscribers.lock().map_err(|_| EventError::Poisoned)?;
        for callback in subscribers.iter() {
            callback(event.clone());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn publish_delivers_event_to_all_subscribers() {
        let bus = EventBus::default();
        let seen = Arc::new(AtomicUsize::new(0));

        for _ in 0..2 {
            let seen = Arc::clone(&seen);
            bus.subscribe(move |event| {
                if event == AppEvent::ApplicationReady {
                    seen.fetch_add(1, Ordering::SeqCst);
                }
            })
            .expect("subscribe should succeed");
        }

        bus.publish(AppEvent::ApplicationReady)
            .expect("publish should succeed");
        assert_eq!(seen.load(Ordering::SeqCst), 2);
        assert_eq!(format!("{:?}", bus), "EventBus { subscribers: 2 }");
    }

    #[test]
    fn publish_without_subscribers_is_a_noop() {
        let bus = EventBus::default();
        bus.publish(AppEvent::ShutdownRequested)
            .expect("publish should succeed");
    }
}
