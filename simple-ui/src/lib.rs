//! Shared GUI plumbing for the Simple series apps.
pub mod budget;
#[cfg(feature = "icon")]
mod icon;
#[cfg(feature = "icons")]
pub mod icons;
pub mod platform;

#[cfg(feature = "icon")]
pub use icon::window_icon;
