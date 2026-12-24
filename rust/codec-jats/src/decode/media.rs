use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

use derive_more::{Deref, DerefMut};
use roxmltree::Node;
use stencila_codec::{Losses, stencila_schema::Reference};
use stencila_codec_jats_trait::has_uri_scheme;

use super::utilities::XLINK;

/// The state of decoding a JATS document
///
/// File context is present only for path decoding. String decoding does not
/// assume that relative references name files in the process's working directory.
#[derive(Default, Deref, DerefMut)]
pub(super) struct DecodeContext {
    #[deref]
    #[deref_mut]
    pub losses: Losses,
    directory: Option<PathBuf>,

    /// The tag name of each element with an id, by that id, used to resolve
    /// the target of a cross-reference that does not state its type
    ids: HashMap<String, String>,

    /// The references of the article being decoded, from each `<ref-list>`
    /// wherever it is in the article
    pub references: Vec<Reference>,
}

impl DecodeContext {
    pub fn new(directory: Option<&Path>, root: &Node) -> Self {
        let ids = root
            .descendants()
            .filter_map(|node| {
                Some((
                    node.attribute("id")?.to_string(),
                    node.tag_name().name().to_string(),
                ))
            })
            .collect();

        Self {
            directory: directory.map(Path::to_path_buf),
            ids,
            ..Default::default()
        }
    }

    /// Get the tag name of the element with an id
    pub fn tag_of(&self, id: &str) -> Option<&str> {
        self.ids.get(id).map(String::as_str)
    }

    /// Create a context for decoding content whose losses are to be discarded
    ///
    /// Everything else is kept, so that media are resolved, and confined to the
    /// document's directory, just as they are elsewhere in the document.
    pub fn discarding(&self) -> Self {
        Self {
            directory: self.directory.clone(),
            ids: self.ids.clone(),
            ..Default::default()
        }
    }

    /// Resolve the `xlink:href` of a media element
    ///
    /// The files of an article are in, or below, its directory. A reference to
    /// anywhere else is recorded as lost, and is not kept, because the document
    /// may be from an untrusted source and anything that later embeds or copies
    /// its media would otherwise read whatever file it names.
    pub fn media(&mut self, node: &Node) -> (String, Option<String>) {
        let href = node.attribute((XLINK, "href")).unwrap_or_default();
        let Some(directory) = &self.directory else {
            return (href.into(), None);
        };
        if href.is_empty() {
            return (href.into(), None);
        }

        // These are not references to files, but a consumer that treats them as
        // one must not be led out of the directory either
        let is_url = href.starts_with('#') || href.starts_with("//") || has_uri_scheme(href);

        match find_file(directory, href) {
            MediaFile::Outside => {
                self.media_lost(node, "outside article directory", href);
                (String::new(), None)
            }
            _ if is_url => (href.into(), None),
            MediaFile::Found(path) => {
                let media_type = mime_guess::from_path(&path).first_raw().map(String::from);
                let reference = path.strip_prefix(directory).unwrap_or(&path);
                (reference.to_string_lossy().into(), media_type)
            }
            MediaFile::Missing => {
                self.media_lost(node, "unresolved", href);
                (href.into(), None)
            }
        }
    }

    /// Record the loss of a media reference
    ///
    /// Includes sibling indices and the original href so callers can identify
    /// individual resources even in long articles.
    fn media_lost(&mut self, node: &Node, reason: &str, href: &str) {
        let mut segments = node
            .ancestors()
            .filter(Node::is_element)
            .map(|node| {
                let tag = node.tag_name().name();
                let index = node
                    .prev_siblings()
                    .skip(1)
                    .filter(|sibling| sibling.has_tag_name(tag))
                    .count()
                    + 1;
                format!("{tag}[{index}]")
            })
            .collect::<Vec<_>>();
        segments.reverse();
        self.losses.add(format!(
            "//{}/@xlink:href ({reason}: {href})",
            segments.join("/")
        ));
    }
}

/// The file that a media reference resolves to
enum MediaFile {
    /// A file in, or below, the directory of the article
    Found(PathBuf),
    /// There is no such file
    Missing,
    /// The reference leads out of the directory of the article
    Outside,
}

/// Find the file that a reference refers to
///
/// Resolves an exact file first, then files whose stem is the entire href
/// basename. Prefers vector originals, then the greatest raster pixel area,
/// then lossless formats. Lexical filename order breaks remaining ties.
fn find_file(directory: &Path, href: &str) -> MediaFile {
    // A protocol-relative URL looks like an absolute path, so is only treated
    // as one if there is such a file
    if leaves_directory(href) && !href.starts_with("//") {
        return MediaFile::Outside;
    }

    // Symlinks are followed when a file is read, so compare their targets
    let Ok(root) = directory.canonicalize() else {
        return MediaFile::Missing;
    };
    let is_inside = |path: &Path| {
        path.canonicalize()
            .is_ok_and(|path| path.starts_with(&root))
    };

    let exact = directory.join(href);
    if exact.is_file() {
        return if is_inside(&exact) {
            MediaFile::Found(exact)
        } else {
            MediaFile::Outside
        };
    }

    let Some(entries) = exact
        .parent()
        .and_then(|parent| std::fs::read_dir(parent).ok())
    else {
        return MediaFile::Missing;
    };
    let (inside, outside): (Vec<_>, Vec<_>) = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.file_stem() == exact.file_name() && path.is_file())
        .partition(|path| is_inside(path));

    let best = inside
        .into_iter()
        .map(|path| (preference(&path), path))
        .min_by(|(rank_a, path_a), (rank_b, path_b)| {
            rank_b.cmp(rank_a).then_with(|| path_a.cmp(path_b))
        });
    match best {
        Some((_, path)) => MediaFile::Found(path),
        None if outside.is_empty() => MediaFile::Missing,
        None => MediaFile::Outside,
    }
}

/// Whether a reference is absolute, or has enough `..` in it to leave the
/// directory that it is relative to
fn leaves_directory(href: &str) -> bool {
    let mut depth = 0usize;
    for component in Path::new(href).components() {
        match component {
            Component::Prefix(..) | Component::RootDir => return true,
            Component::ParentDir => match depth.checked_sub(1) {
                Some(parent) => depth = parent,
                None => return true,
            },
            Component::Normal(..) => depth += 1,
            Component::CurDir => {}
        }
    }
    false
}

fn preference(path: &Path) -> (bool, u64, u8) {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let vector = matches!(extension.as_str(), "svg" | "eps" | "pdf");
    let pixels = image::image_dimensions(path)
        .map(|(w, h)| u64::from(w) * u64::from(h))
        .unwrap_or_default();
    let format = match extension.as_str() {
        "svg" => 7,
        "eps" => 6,
        "pdf" => 5,
        "tif" | "tiff" => 4,
        "png" => 3,
        "jpg" | "jpeg" => 2,
        "gif" => 1,
        _ => 0,
    };
    (vector, pixels, format)
}
