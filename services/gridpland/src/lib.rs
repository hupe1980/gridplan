//! The service of gridplan: one folder of streets, kept answered.
//!
//! The folder is the truth. [`Planner`] watches it, answers what changed with the code of the
//! command line, writes the same files and records every changed answer as an event; [`router`]
//! shows its state to the desk, to other programs and to agents. Everything that is not about
//! streets comes from [`gridplan_service`].
#![forbid(unsafe_code)]

mod api;
mod mcp;
mod planner;
mod view;

pub use api::router;
pub use planner::Planner;
