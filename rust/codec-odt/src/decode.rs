use std::{collections::HashMap, fs::File, io::Read, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use roxmltree::Document;
use zip::{ZipArchive, result::ZipError};

use stencila_codec::{
    DecodeInfo, Losses,
    eyre::Result,
    stencila_format::Format,
    stencila_schema::{Block, Inline, Node, VisitorMut, WalkControl},
};

const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";

fn read_xml(zip: &mut ZipArchive<File>, name: &str) -> Result<Option<String>> {
    let mut xml = String::new();
    match zip.by_name(name) {
        Ok(mut part) => part.read_to_string(&mut xml)?,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some(xml))
}

/// Pandoc returns paths within the archive. Only resolve those paths against
/// the archive, retaining the original bytes, including for vector images.
pub(super) fn embed_images(path: &Path, node: &mut Node, info: &mut DecodeInfo) -> Result<()> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    let manifest = read_xml(&mut zip, "META-INF/manifest.xml")?;
    let manifest = manifest.as_deref().map(Document::parse).transpose()?;
    let types = manifest
        .iter()
        .flat_map(|doc| doc.descendants())
        .filter_map(|entry| {
            let name = entry.attribute((MANIFEST, "full-path"))?;
            let mime = entry.attribute((MANIFEST, "media-type"))?;
            mime.starts_with("image/").then_some((name, mime))
        })
        .collect();
    Images {
        zip,
        types,
        losses: &mut info.losses,
    }
    .walk(node);
    Ok(())
}

struct Images<'a> {
    zip: ZipArchive<File>,
    types: HashMap<&'a str, &'a str>,
    losses: &'a mut Losses,
}

impl Images<'_> {
    fn embed(&mut self, url: &mut String) {
        let name = url.strip_prefix("./").unwrap_or(url);
        let mime = if let Some(mime) = self.types.get(name) {
            mime.to_string()
        } else if name.starts_with("Pictures/") {
            match Format::from_url(name) {
                Format::Svg => "image/svg+xml".to_string(),
                format if format.is_image() => format.media_type(),
                _ => return self.losses.add("ImageObject.contentUrl"),
            }
        } else {
            return;
        };
        let mut bytes = Vec::new();
        if let Ok(mut part) = self.zip.by_name(name)
            && part.read_to_end(&mut bytes).is_ok()
        {
            *url = format!("data:{mime};base64,{}", STANDARD.encode(bytes));
        } else {
            self.losses.add("ImageObject.contentUrl");
        }
    }
}

impl VisitorMut for Images<'_> {
    fn visit_block(&mut self, block: &mut Block) -> WalkControl {
        if let Block::ImageObject(image) = block {
            self.embed(&mut image.content_url);
        }
        WalkControl::Continue
    }

    fn visit_inline(&mut self, inline: &mut Inline) -> WalkControl {
        if let Inline::ImageObject(image) = inline {
            self.embed(&mut image.content_url);
        }
        WalkControl::Continue
    }
}
