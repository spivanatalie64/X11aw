//! X11aw
//!
//! The AcreetionOS code editor windowing abstraction layer.
//! This library provides a hyper-fast, low-overhead interface to Wayland and X11
//! specifically tailored for embedding Servo and native terminal surfaces via XEMBED.

pub mod x11;
pub mod wayland;
pub mod embed;
pub mod ffi;

/// Represents a raw OS window context that can be passed to Servo's compositor.
pub struct WindowContext {
    // Internal opaque handles will go here
}

impl WindowContext {
    pub fn new() -> Result<Self, &'static str> {
        Ok(WindowContext {})
    }
}
