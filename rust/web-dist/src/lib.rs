use rust_embed::RustEmbed;
use stencila_version::STENCILA_VERSION;

/// The path where web assets are served in development mode
const WEB_STATIC_PATH_DEV: &str = "/~static/dev";

/// Get the unversioned path where web assets are served in development mode
pub fn web_static_path_dev() -> String {
    WEB_STATIC_PATH_DEV.to_string()
}

/// Get the versioned path where web assets are served in production mode
pub fn web_static_path_versioned() -> String {
    ["/~static/", STENCILA_VERSION].concat()
}

/// The static asset path used by the local server and rendered sites.
pub fn web_static_path() -> String {
    if cfg!(debug_assertions) {
        web_static_path_dev()
    } else {
        web_static_path_versioned()
    }
}

/// Web interface distribution bundled into binary
///
/// During development these are served directly from the folder but are
/// embedded into the binary on release builds.
///
/// In release builds, only include Brotli-compressed files, images, and web
/// fonts to minimize binary size (~3 MB vs ~50 MB). In debug builds, also
/// include uncompressed CSS, JS (and source maps for easier debugging) because
/// only uncompressed files are served during dev (see note for
/// `STATIC_ENCODINGS` in rust/server/src/statics.rs).
#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/../../web/dist"]
#[exclude = ".gitignore"]
#[cfg_attr(not(debug_assertions), include = "*.br")]
#[cfg_attr(not(debug_assertions), include = "*.png")]
#[cfg_attr(not(debug_assertions), include = "*.woff2")]
#[cfg_attr(debug_assertions, include = "*.br")]
#[cfg_attr(debug_assertions, include = "*.png")]
#[cfg_attr(debug_assertions, include = "*.woff2")]
#[cfg_attr(debug_assertions, include = "*.css")]
#[cfg_attr(debug_assertions, include = "*.js")]
#[cfg_attr(debug_assertions, include = "*.map")]
pub struct Web;

impl Web {
    /// Read an asset for a static file or browser capture. Release binaries
    /// store scripts and styles compressed for HTTP delivery.
    pub fn asset(path: &str) -> std::io::Result<Option<Vec<u8>>> {
        if let Some(file) = Self::get(path) {
            return Ok(Some(file.data.into_owned()));
        }
        let Some(file) = Self::get(&format!("{path}.br")) else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut file.data.as_ref(), &mut bytes)?;
        Ok(Some(bytes))
    }

    /// Write the distribution once per export, using ordinary files so a
    /// static host does not need to negotiate Brotli compression.
    pub fn export(directory: &std::path::Path) -> std::io::Result<()> {
        for entry in Self::iter() {
            let path = entry.strip_suffix(".br").unwrap_or(&entry);
            if path.ends_with(".map") || (path != entry.as_ref() && Self::get(path).is_some()) {
                continue;
            }
            let target = directory.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            if let Some(bytes) = Self::asset(path)? {
                std::fs::write(target, bytes)?;
            }
        }
        Ok(())
    }
}
