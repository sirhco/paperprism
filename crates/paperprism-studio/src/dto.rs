//! Wire types shared by SSR handlers and hydrated components. Keep these
//! tiny and serde-friendly so they compile under both `ssr` and `hydrate`
//! feature sets.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyEntry {
    pub provider: String,
    pub present: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeySetReq {
    pub key: String,
}
