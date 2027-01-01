//! AlbumCraft without a window: the library (`library::Store`, folder scan, the background
//! picture loader), the command layer agents and the UI use (`commands`), the MCP server, and
//! everything that reads or writes picture files (loading, EXIF, raw previews, GPS, thumbnails,
//! export, web gallery, movie).
//!
//! The edit pipeline is `albumcraft-edit`; its modules are re-exported here, and `imaging` adds
//! reading pictures from files to it.

pub use albumcraft_edit::{auto, decor, develop, framing, geometry, looks, lut, steps};

pub use albumcraft_ai as ai;

pub mod analysis;
pub mod catalogue;
pub mod cms;
pub mod commands;
pub mod control;
pub mod exifinfo;
pub mod face_groups;
#[cfg(test)]
mod face_tuning;
pub mod faces;
pub mod export;
pub mod filemeta;
pub mod files;
pub mod fonts;
pub mod gallery;
pub mod geo;
pub mod geotag;
pub mod heif;
pub mod imaging;
pub mod import;
pub mod import_plan;
pub mod import_tx;
#[cfg(test)]
mod perf_tests;
pub mod library;
pub mod locale;
pub mod luts;
pub mod mail;
pub mod mcp;
pub mod movie;
pub mod msg;
pub mod online;
pub mod collage;
mod portable;
pub mod print;
pub mod raw;
pub mod remote;
pub mod rename;
pub mod camera_numbers;
#[cfg(test)]
mod camera_audit_tests;
pub mod rename_tx;
#[cfg(test)]
mod rename_audit_tests;
pub mod saving;
pub mod immich;
pub mod slides;
pub mod smart_albums;
pub mod smart_search;
pub mod stacks;
pub mod tag_proposals;
pub mod tags;
pub mod taken;
pub mod thumbcache;
pub mod video;
pub mod vocabulary;
pub mod xmp;
pub mod xmp_sync;
