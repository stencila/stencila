use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

/// Legacy workspace metadata retained when reading and editing existing configuration.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    /// Retired Stencila Cloud workspace ID.
    pub id: Option<String>,

    /// Retired Stencila Cloud workspace watch ID.
    pub watch: Option<String>,
}
