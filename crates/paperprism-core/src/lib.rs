//! Core types, traits, and shared schemas for PaperPrism.
//!
//! This crate has no network or provider dependencies and is safe to embed
//! anywhere — CLI, MCP server, Studio, skill shim.

pub mod agent;
pub mod content;
pub mod context;
pub mod error;
pub mod event;
pub mod exp_mode;
pub mod manifest;
pub mod mflux;
pub mod provider;

pub use agent::{Agent, AgentKind};
pub use content::{ContentPart, ImageData};
pub use context::{
    EvalArtifact, EvalDim, IterationArtifact, OptimizedInput, PlanArtifact, RunContext, RunMeta,
    SourceInputs, StyleArtifact, TaskKind,
};
pub use error::{AgentError, PipelineError, ProviderError};
pub use event::{CriticVerdict, EventSink, ImageId, NoopEventSink, PipelineEvent};
pub use exp_mode::{CriticLoopConfig, ExpMode};
pub use manifest::{Manifest, ManifestDefaults, ManifestItem, ProviderRef};
pub use mflux::{MfluxCaps, MfluxOptions, MfluxTask, MfluxVariant};
pub use provider::{
    ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderId, VlmProvider, VlmRequest,
    VlmResponse,
};
