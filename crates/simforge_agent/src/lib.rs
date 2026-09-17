//! Validated asset proposals and bounded graph-edit episodes.
//!
//! Proposal JSON is treated as untrusted data. This crate does not load model
//! providers or execute scripts; callers decide when a validated recipe is used.

mod environment;
mod proposal;

pub use environment::{
    EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
    StepOutcome,
};
pub use proposal::{
    PROPOSAL_SCHEMA_VERSION, Proposal, ProposalError, ProposalPolicy, ProposalProvenance,
};
