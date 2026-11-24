//! Validates asset proposals and runs bounded graph-edit episodes. Proposal
//! JSON is untrusted input. This crate loads no model providers or scripts.

mod environment;
mod proposal;

pub use environment::{
    EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
    StepOutcome,
};
pub use proposal::{
    PROPOSAL_SCHEMA_VERSION, Proposal, ProposalError, ProposalPolicy, ProposalProvenance,
};
