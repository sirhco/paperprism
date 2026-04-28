use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("provider transport: {0}")]
    Transport(String),

    #[error("provider rate limited")]
    RateLimited,

    #[error("provider returned malformed response: {0}")]
    Malformed(String),

    #[error("provider does not support requested capability: {0}")]
    Unsupported(String),

    #[error("provider auth failed: {0}")]
    Auth(String),

    #[error("provider unavailable: {0}")]
    Unavailable(String),
}

#[derive(Debug, Error)]
pub enum AgentError {
    #[error(transparent)]
    Provider(#[from] ProviderError),

    #[error("missing required input: {0}")]
    MissingInput(&'static str),

    #[error("agent failed: {0}")]
    Failed(String),
}

#[derive(Debug, Error)]
pub enum PipelineError {
    #[error(transparent)]
    Agent(#[from] AgentError),

    #[error("pipeline aborted: {0}")]
    Aborted(String),

    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}
