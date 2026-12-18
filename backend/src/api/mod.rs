//! One exported function per simulated HTTP endpoint.
//!
//! Endpoint names follow the route they stand for, in camelCase for JS:
//! `GET /user/{id}` is `getUser(id)`, `POST /user` is `createUser(payload)`.
//! Each function calls [`crate::db::connection`] itself and opens a short
//! transaction, so endpoints stay independent of each other.

pub mod overview;
pub mod project;
pub mod reset;
pub mod seed;
pub mod tenant;
pub mod user;
