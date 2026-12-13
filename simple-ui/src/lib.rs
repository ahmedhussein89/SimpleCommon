//! Shared GUI plumbing for the Simple series apps.
pub mod budget;
#[cfg(feature = "icon")]
mod icon;
pub mod platform;

#[cfg(feature = "icon")]
pub use icon::window_icon;
