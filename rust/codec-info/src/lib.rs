mod losses;
mod mapping;
mod messages;
mod page_map;
mod poshmap;
mod positions;
mod shifter;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

pub use losses::*;
pub use mapping::*;
pub use messages::*;
pub use page_map::*;
pub use poshmap::*;
pub use positions::*;
pub use shifter::*;

pub use stencila_node_type::ContentType;

/// Information which may be returned when decoding content to a node
#[derive(Default)]
pub struct DecodeInfo {
    /// Any messages generated while decoding
    pub messages: Messages,

    /// The losses when the decoding content to a node
    pub losses: Losses,

    /// The mapping between content locations and the decoded node and its children
    pub mapping: Mapping,

    /// The mapping between the regions of pages of the source and the decoded node
    /// and its children
    pub page_map: PageMap,
}

impl DecodeInfo {
    /// Create an empty set on decoding information
    pub fn none() -> Self {
        Self {
            messages: Messages::none(),
            losses: Losses::none(),
            mapping: Mapping::none(),
            page_map: PageMap::none(),
        }
    }
}

/// Information which may be returned when encoding a node to content
#[derive(Default)]

pub struct EncodeInfo {
    /// The losses when encoding the node to content
    pub losses: Losses,

    /// The mapping between content location and the node and its children
    pub mapping: Mapping,

    /// Additional filesystem assets written while encoding.
    ///
    /// Examples include extracted media files written next to Markdown, HTML,
    /// or LaTeX outputs.
    pub assets: Vec<EncodedAsset>,
}

impl EncodeInfo {
    /// Create an empty set on encodings information
    pub fn none() -> Self {
        Self {
            losses: Losses::none(),
            mapping: Mapping::none(),
            assets: Vec::new(),
        }
    }
}

/// A filesystem asset emitted alongside an encoded document.
///
/// Records the originating node and its role in the exported document.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedAsset {
    /// Path to the file on disk.
    pub path: PathBuf,

    /// Stringified [`NodeId`](stencila_node_id::NodeId) of the node that
    /// originated this asset, when known.
    pub node_id: Option<String>,

    /// Type of the originating node (e.g. `"CodeChunk"`, `"MathBlock"`,
    /// `"ImageObject"`), when known.
    pub node_type: Option<String>,

    /// Role of the asset relative to its source. Conventional values include
    /// `"computational-output"`, `"math-image"`, `"table-image"`, `"figure"`,
    /// and `"document"`.
    pub role: Option<String>,

    /// Human-readable title for this asset, when known.
    ///
    /// For generated media this is usually derived from the nearest labelled
    /// Figure or CodeChunk caption, so downstream consumers can show a
    /// useful title instead of falling back to the file name.
    pub title: Option<String>,

    /// Human-readable description for this asset, when known.
    ///
    /// For generated media this is usually the full nearest labelled Figure or
    /// CodeChunk caption, while `title` may be shortened for display.
    pub description: Option<String>,
}

impl EncodedAsset {
    /// Build an asset record carrying just a path.
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            ..Default::default()
        }
    }
}

impl From<PathBuf> for EncodedAsset {
    fn from(path: PathBuf) -> Self {
        Self::new(path)
    }
}
