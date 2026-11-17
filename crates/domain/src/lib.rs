//! Pure domain rules of the BoxingGPT analysis chain.
//!
//! No input or output, no async runtime, no database: only types and rules
//! that every adapter (`vision`, `media`, `worker`) builds on.

pub mod appearance;
pub mod bout_events;
pub mod events;
pub mod filter;
pub mod groups;
pub mod keypoints;
pub mod pose;
pub mod round_events;
pub mod rounds;
pub mod strike_attributes;
pub mod strike_features;
