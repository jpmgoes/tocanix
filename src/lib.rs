//! Shared data contracts and the local service implementation.
#[path = "shared/activity.rs"]
pub mod activity;
#[path = "shared/locale.rs"]
pub mod locale;
#[cfg(feature = "server")]
#[path = "server/provider.rs"]
pub mod provider;
#[cfg(feature = "server")]
#[path = "server/relay.rs"]
mod relay;
#[cfg(feature = "server")]
#[path = "server/session.rs"]
pub mod session;
pub mod shared;
