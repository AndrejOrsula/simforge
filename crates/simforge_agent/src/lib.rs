//! Bounded graph-edit episodes exposed as Gymnasium environments, and checks for
//! untrusted recipe proposals.
//!
//! [`GraphEnv`] implements [`gymnasium::Env`] over [`GraphEnvironment`]. Proposal JSON is
//! untrusted input; this crate runs no scripts.

mod environment;
mod gym;
mod proposal;

pub use environment::{
    EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
    StepOutcome,
};
pub use gym::{
    GRAPH_NODES_KEY, GraphEnv, GraphEnvConfig, GymGraphEvaluator, STEP_KEY, discrete_action,
};
pub use gymnasium;
pub use ndarray;
pub use proposal::{
    PROPOSAL_SCHEMA_VERSION, Proposal, ProposalError, ProposalPolicy, ProposalProvenance,
};
