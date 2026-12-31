//! Shared data contracts and the local service implementation.
#[path = "shared/activity.rs"]
pub mod activity;
#[path = "shared/locale.rs"]
pub mod locale;
#[path = "server/provider.rs"]
pub mod provider;
#[path = "server/relay.rs"]
mod relay;
#[path = "server/session.rs"]
pub mod session;
pub mod shared;
