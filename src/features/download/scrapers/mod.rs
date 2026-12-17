//! Provider implementations, grouped by the extraction strategy they share.
//!
//! These are mechanism, not endpoints: several download endpoints call into the
//! same provider module. They are private to the download feature.

pub mod filehosts;
pub mod misc;
pub mod patterns;
pub mod pinterest;
pub mod shared;
pub mod social;
pub mod tiktok;
pub mod twitter;
pub mod youtube;
pub mod ytdl;
