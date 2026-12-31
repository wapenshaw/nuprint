//! Pure printer protocol code: canonical rasters, framing, codecs and exchange plans.
//!
//! Nothing in this crate performs I/O, so every behavior is testable without Bluetooth.

#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]

pub mod bitmap;
pub mod driver;
pub mod iprint;
pub mod luck;
pub mod thermo;

pub use bitmap::{BitmapError, MonoBitmap};
pub use driver::{
    CompletionPolicy, Density, DeviceInfo, DiagnosticQuery, ExchangePlan, FeedCapability, FlowControl, Handshake,
    NotificationDecoder, PlanStep, PrintRequest, PrinterDriver, ProtocolError, ProtocolEvent, StatusFlag, StatusReport,
    StatusTiming,
};
