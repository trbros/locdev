//! File storage for development: an S3-compatible server that checks
//! signatures like the real one, a small client for the user's own buckets,
//! and the code that connects a project to either.

pub mod client;
pub mod form;
pub mod kit;
pub mod provider;
pub mod server;
pub mod sigv4;
pub mod store;
pub mod xml;
