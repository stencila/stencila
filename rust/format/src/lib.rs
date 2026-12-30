//! Provides the `Format` enum and utility functions for working with document formats

use std::{
    fmt::Display,
    path::{Path, PathBuf},
    str::FromStr,
};

use eyre::{Report, Result};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::EnumIter;

#[derive(
    Debug,
    Default,
    Clone,
    PartialOrd,
    PartialEq,
    Eq,
    Ord,
    Hash,
    EnumIter,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[serde_with(crate = "serde_with")]
pub enum Format {
    // Grouped and ordered as most appropriate for documentation
    // Markup formats
    Dom,
    Html,
    Jats,
    Tei,
    // Markdown and derivatives
    Markdown, // Commonmark Markdown with GitHub Flavored Markdown extensions (as in the `markdown` crate)
    Smd,
    Qmd,
    Myst,
    Llmd,
    // Typesetting / text formats
    Latex,
    Rnw,
    Pdf,
    Text,
    // Notebook formats
    Ipynb,
    // Word processor formats
    Docx,
    GDocx,
    M365Docx,
    Odt,
    // Math languages
    AsciiMath,
    Tex,
    // Programming languages
    Bash,
    Shell,
    JavaScript,
    Jinja,
    Python,
    R,
    Rhai,
    TypeScript,
    Rust,
    Julia,
    Matlab,
    // Workflow languages
    Snakemake,
    Nextflow,
    // Database query languages
    Cypher,
    Sql,
    // Diagramming languages
    Dot,
    Mermaid,
    // Visualization JSON specs and languages
    Cytoscape,
    Echarts,
    Plotly,
    VegaLite,
    // Styling languages
    Tailwind,
    Css,
    // Data serialization formats
    AtProtoJson,
    Automerge,
    Json,
    JsonZip,
    Json5,
    JsonLd,
    MiraJsonLd,
    Cbor,
    CborZstd,
    Toml,
    Yaml,
    Lexical,
    Koenig,
    Tiptap,
    OxaJson,
    OxaYaml,
    Pandoc,
    // Bibliographic data formats
    Csl,
    Cff,
    Bibtex,
    // Tabular data formats
    Csv,
    Tsv,
    Parquet,
    Arrow,
    // Spreadsheet formats
    Xlsx,
    Xls,
    Ods,
    // Image formats
    Gif,
    Jpeg,
    Png,
    Svg,
    WebP,
    // Audio formats
    Aac,
    Flac,
    Mp3,
    Ogg,
    Wav,
    // Video formats
    Avi,
    Mkv,
    Mov,
    Mp4,
    Ogv,
    WebM,
    Wmv,
    // Directories, bundles and archives
    Directory,
    Swb,
    Meca,
    PmcOa,
    // Development focussed formats
    Debug,
    // Email formats
    Email,
    Mjml,
    // Other arbitrary format, not listed above
    Other(String),
    // Unknown format
    #[default]
    Unknown,
}

impl Format {
    /// Get the name of a format to use when displayed
    pub fn name(&self) -> &str {
        use Format::*;
        match self {
            Aac => "AAC",
            Arrow => "Apache Arrow",
            AtProtoJson => "AT Protocol JSON",
            AsciiMath => "AsciiMath",
            Automerge => "Automerge",
            Avi => "AVI",
            Bash => "Bash",
            Bibtex => "BibTeX",
            Cbor => "CBOR",
            CborZstd => "CBOR+Zstd",
            Cff => "Citation File Format",
            Csl => "CSL-JSON",
            Css => "CSS",
            Csv => "CSV",
            Cypher => "Cypher",
            Cytoscape => "Cytoscape",
            Debug => "Debug",
            Directory => "Directory",
            Docx => "Microsoft Word",
            Dom => "DOM HTML",
            Dot => "Graphviz DOT",
            Echarts => "ECharts",
            Email => "Email HTML",
            Flac => "FLAC",
            GDocx => "Google Docs (DOCX)",
            M365Docx => "Microsoft 365 (DOCX)",
            Gif => "GIF",
            Html => "HTML",
            Ipynb => "IPYNB",
            Jats => "JATS",
            JavaScript => "JavaScript",
            Jinja => "Jinja",
            Jpeg => "JPEG",
            Json => "JSON",
            Json5 => "JSON5",
            JsonLd => "JSON-LD",
            MiraJsonLd => "MIRA JSON-LD",
            JsonZip => "JSON+Zip",
            Julia => "Julia",
            Koenig => "Koenig JSON",
            Latex => "LaTeX",
            Lexical => "Lexical JSON",
            Llmd => "LLM Markdown",
            Markdown => "Markdown",
            Meca => "Meca",
            Mermaid => "Mermaid",
            Mjml => "MJML",
            Mkv => "Matroska",
            Mov => "QuickTime",
            Mp3 => "MPEG-3",
            Mp4 => "MPEG-4",
            Myst => "MyST Markdown",
            Matlab => "MATLAB",
            Nextflow => "Nextflow",
            Ods => "OpenDocument Spreadsheet",
            Odt => "OpenDocument Text",
            OxaJson => "OXA JSON",
            OxaYaml => "OXA YAML",
            Ogg => "Ogg Vorbis",
            Ogv => "Ogg Vorbis Video",
            Pandoc => "Pandoc AST",
            Parquet => "Apache Parquet",
            Pdf => "PDF",
            PmcOa => "PubMed Central OA Package",
            Plotly => "Plotly",
            Png => "PNG",
            Python => "Python",
            Qmd => "Quarto Markdown",
            R => "R",
            Rhai => "Rhai",
            Rnw => "R+LaTeX",
            Rust => "Rust",
            Shell => "Shell",
            Smd => "Stencila Markdown",
            Snakemake => "Snakemake",
            Sql => "SQL",
            Svg => "SVG",
            Swb => "Stencila Web Bundle",
            Tailwind => "Tailwind",
            Tei => "TEI",
            Tex => "TeX",
            Text => "Plain text",
            Tiptap => "Tiptap JSON",
            Toml => "TOML",
            Tsv => "TSV",
            TypeScript => "TypeScript",
            VegaLite => "Vega-Lite",
            Wav => "WAV",
            WebM => "WebM",
            WebP => "WebP",
            Wmv => "Windows Media Video",
            Xls => "Microsoft Excel (XLS)",
            Xlsx => "Microsoft Excel",
            Yaml => "YAML",
            Other(name) => name,
            Unknown => "Unknown",
        }
    }

    /// Get the rank of the preference for the format
    ///
    /// A lower rank indicates a higher preference. Used when resolving a
    /// URL path to a file when there is more than one file that matches the path.
    pub fn rank(&self) -> u8 {
        use Format::*;
        match self {
            Json | JsonZip | Json5 | JsonLd | Automerge | Cbor | CborZstd | Yaml => 0,
            Html | Jats | Markdown => 1,
            _ => u8::MAX,
        }
    }

    /// Is this an other format?
    pub fn is_other(&self) -> bool {
        use Format::*;
        matches!(self, Other(..))
    }

    /// Is this an unknown format?
    pub fn is_unknown(&self) -> bool {
        use Format::*;
        matches!(self, Unknown)
    }

    /// Is this a lossless format for Stencila nodes?
    pub fn is_lossless(&self) -> bool {
        use Format::*;
        matches!(
            self,
            Automerge | Cbor | CborZstd | Json | Json5 | JsonLd | JsonZip | Yaml
        )
    }

    /// Is this a lossy format for Stencila nodes?
    pub fn is_lossy(&self) -> bool {
        !self.is_lossless()
    }

    /// Is this a binary format?
    pub fn is_binary(&self) -> bool {
        use Format::*;
        matches!(
            self,
            Arrow
                | Automerge
                | Cbor
                | CborZstd
                | Docx
                | GDocx
                | JsonZip
                | M365Docx
                | Meca
                | Ods
                | Odt
                | Parquet
                | Pdf
                | PmcOa
                | Xls
                | Xlsx
        ) || self.is_media()
            || self.is_other()
            || self.is_unknown()
    }

    /// Is this a media format (image, audio or video) ?
    pub fn is_media(&self) -> bool {
        self.is_image() || self.is_audio() || self.is_video()
    }

    /// Is this an image format?
    pub fn is_image(&self) -> bool {
        use Format::*;
        matches!(self, Gif | Jpeg | Png | Svg | WebP)
    }

    /// Is this an audio format?
    pub fn is_audio(&self) -> bool {
        use Format::*;
        matches!(self, Aac | Flac | Mp3 | Ogg | Wav)
    }

    /// Is this a video format?
    pub fn is_video(&self) -> bool {
        use Format::*;
        matches!(self, Avi | Mkv | Mov | Mp4 | Ogv | WebM | Wmv)
    }

    /// Is this a tabular data format?
    pub fn is_datatable(&self) -> bool {
        use Format::*;
        matches!(self, Csv | Tsv | Parquet | Arrow | Xlsx | Xls | Ods)
    }

    /// Is this a source, workflow, query, diagramming, or styling code format?
    pub fn is_code(&self) -> bool {
        use Format::*;
        matches!(
            self,
            Bash | Shell
                | JavaScript
                | TypeScript
                | Jinja
                | Python
                | R
                | Rhai
                | Rust
                | Julia
                | Matlab
                | Snakemake
                | Nextflow
                | Cypher
                | Sql
                | Dot
                | Mermaid
                | Tailwind
                | Css
        )
    }

    /// Is this format a visualization format?
    pub fn is_viz(&self) -> bool {
        matches!(
            self,
            Format::Cytoscape
                | Format::Echarts
                | Format::Mermaid
                | Format::Plotly
                | Format::VegaLite
        )
    }

    /// Is this format a flavor of JSON?
    pub fn is_json_flavor(&self) -> bool {
        use Format::*;
        matches!(
            self,
            Json | Json5
                | JsonLd
                | MiraJsonLd
                | Ipynb
                | Lexical
                | Koenig
                | Tiptap
                | Cytoscape
                | Echarts
                | Plotly
                | VegaLite
        )
    }

    /// Is this format a flavor of Markdown?
    pub fn is_markdown_flavor(&self) -> bool {
        use Format::*;
        matches!(self, Markdown | Smd | Myst | Qmd | Llmd)
    }

    /// Is this format a flavor of XML?
    pub fn is_xml_flavor(&self) -> bool {
        use Format::*;
        matches!(self, Jats | Tei)
    }

    /// Resolve a [`Format`] from a name for the format
    ///
    /// Also includes kernel names e.g "nodejs" & "quickjs" so that we
    /// can associate those names with a language
    pub fn from_name(name: &str) -> Self {
        use Format::*;
        match name.to_lowercase().trim() {
            "aac" => Aac,
            "arrow" => Arrow,
            "atprotojson" | "atproto.json" => AtProtoJson,
            "asciimath" => AsciiMath,
            "automerge" => Automerge,
            "avi" => Avi,
            "bash" => Bash,
            "bibtex" | "bib" => Bibtex,
            "cbor" => Cbor,
            "czst" | "cborzstd" | "cbor.zstd" => CborZstd,
            "cff" => Cff,
            "csl" => Csl,
            "css" => Css,
            "csv" => Csv,
            "cypher" | "cyp" | "cql" => Cypher,
            "cytoscape" => Cytoscape,
            "debug" => Debug,
            "directory" | "dir" => Directory,
            "docx" => Docx,
            "dom" | "dom.html" => Dom,
            "dot" => Dot,
            "echarts" => Echarts,
            "email" | "email.html" => Email,
            "flac" => Flac,
            "gdocx" => GDocx,
            "m365docx" => M365Docx,
            "gif" => Gif,
            "html" => Html,
            "ipynb" => Ipynb,
            "jats" | "jats.xml" => Jats,
            "javascript" | "js" | "mjs" | "cjs" | "jsx" | "nodejs" | "quickjs" => JavaScript,
            "jinja" => Jinja,
            "jpeg" | "jpg" => Jpeg,
            "json" => Json,
            "json5" => Json5,
            "jsonld" | "json-ld" => JsonLd,
            "mira" | "mira-jsonld" | "mirajsonld" | "mira.jsonld" => MiraJsonLd,
            "jsonzip" | "json.zip" => JsonZip,
            "julia" | "jl" => Julia,
            "koenig" => Koenig,
            "latex" => Latex,
            "lexical" => Lexical,
            "tiptap" | "prosemirror" => Tiptap,
            "llmd" | "llmmd" => Llmd,
            "markdown" | "md" => Markdown,
            "matlab" | "m" => Matlab,
            "meca" => Meca,
            "mermaid" => Mermaid,
            "mjml" => Mjml,
            "mkv" => Mkv,
            "mov" => Mov,
            "mp3" => Mp3,
            "mp4" => Mp4,
            "myst" => Myst,
            "nextflow" | "nextflow.config" | "nf" => Nextflow,
            "ods" => Ods,
            "odt" => Odt,
            "ogg" => Ogg,
            "oxa" | "oxa.json" | "oxajson" => OxaJson,
            "oxa.yaml" | "oxa.yml" | "oxayaml" => OxaYaml,
            "ogv" => Ogv,
            "pandoc" => Pandoc,
            "parquet" => Parquet,
            "pdf" => Pdf,
            "plotly" => Plotly,
            "pmcoa" => PmcOa,
            "png" => Png,
            "python" | "py" | "pyw" => Python,
            "qmd" => Qmd,
            "r" => R,
            "rhai" => Rhai,
            "rnw" => Rnw,
            "rs" | "rust" => Rust,
            "shell" | "sh" => Shell,
            "smd" => Smd,
            "snakefile" | "snakemake" | "smk" => Snakemake,
            "sql" => Sql,
            "svg" => Svg,
            "swb" => Swb,
            "tailwind" => Tailwind,
            "tei" | "tei.xml" => Tei,
            "tex" => Tex,
            "text" | "txt" => Text,
            "toml" => Toml,
            "tsv" | "tab" => Tsv,
            "typescript" | "ts" | "mts" | "cts" | "tsx" => TypeScript,
            "unknown" => Unknown,
            "vegalite" | "vega-lite" => VegaLite,
            "wav" => Wav,
            "webm" => WebM,
            "webp" => WebP,
            "wmv" => Wmv,
            "xls" => Xls,
            "xlsx" => Xlsx,
            "yaml" | "yml" => Yaml,
            _ => Other(name.to_string()),
        }
    }

    /// Resolve a [`Format`] from a file path
    pub fn from_path(path: &Path) -> Self {
        use Format::*;

        if path.is_dir() {
            return Directory;
        }

        if path.file_name().and_then(|name| name.to_str()) == Some("nextflow.config") {
            return Nextflow;
        }

        // Catch "double extensions" here
        let path_string = path.to_string_lossy();
        for (end, format) in [
            (".atproto.json", AtProtoJson),
            (".cbor.zstd", CborZstd),
            (".dom.html", Dom),
            (".email.html", Email),
            (".jats.xml", Jats),
            (".json.zip", JsonZip),
            (".mira.json", MiraJsonLd),
            (".mira.jsonld", MiraJsonLd),
            (".oxa.json", OxaJson),
            (".oxa.yaml", OxaYaml),
            (".oxa.yml", OxaYaml),
            (".tei.xml", Tei),
            // GROBID TEI is often distributed gzip compressed (e.g. by OpenAlex)
            (".tei.xml.gz", Tei),
        ] {
            if path_string.ends_with(end) {
                return format;
            }
        }

        // Resolve from extension or filename (if no extension)
        let name = match path.extension() {
            Some(ext) => ext,
            None => match path.file_name() {
                Some(name) => name,
                None => path.as_os_str(),
            },
        };
        Self::from_name(&name.to_string_lossy())
    }

    /// Resolve a [`Format`] from a URL
    pub fn from_url<S: AsRef<str>>(string: S) -> Self {
        Self::from_path(&PathBuf::from(string.as_ref()))
    }

    /// Resolve a [`Format`] from a IANA media type
    ///
    /// See https://www.iana.org/assignments/media-types/media-types.xhtml
    pub fn from_media_type<S: AsRef<str>>(string: S) -> Result<Self> {
        // This is home grown implementation avoids depending on the `mime_guess`
        // crate for no other reason that adding a dependency. That may be reviewed in the future.
        let media_type = string.as_ref();

        use Format::*;
        match media_type {
            // Only include explicit mappings where Format::from_name would not match
            // the part after the slash, or where there are special cases
            "application/cbor+zstd" => Ok(CborZstd),
            "application/json+zip" => Ok(JsonZip),
            "application/ld+json" => Ok(JsonLd),
            "application/vnd.oxa+json" => Ok(OxaJson),
            "application/vnd.oxa+yaml" => Ok(OxaYaml),
            "application/vnd.citationstyles.csl+json" => Ok(Csl),
            "application/vnd.ms-excel" => Ok(Xls),
            "application/vnd.oasis.opendocument.spreadsheet" => Ok(Ods),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Ok(Xlsx),
            "audio/mp4" => Ok(Aac), // M4A files use audio/mp4 MIME type but are AAC format
            "audio/mpeg" => Ok(Mp3),
            "application/tei+xml" => Ok(Tei),
            "image/svg+xml" => Ok(Svg),
            "text/jats+xml" => Ok(Jats),
            "text/plain" => Ok(Text),
            "video/quicktime" => Ok(Mov),
            "video/x-msvideo" => Ok(Avi),
            // Visualization formats use prefix matching to be robust to version changes
            _ if media_type.starts_with("application/vnd.cytoscape") => Ok(Cytoscape),
            _ if media_type.starts_with("application/vnd.apache.echarts") => Ok(Echarts),
            _ if media_type.starts_with("application/vnd.plotly") => Ok(Plotly),
            _ if media_type.starts_with("application/vnd.vegalite")
                || media_type.starts_with("application/vnd.vega-lite") =>
            {
                Ok(VegaLite)
            }
            _ if media_type.starts_with("text/vnd.mermaid") => Ok(Mermaid),
            _ => {
                let name = if let Some((.., name)) = media_type.split_once('/') {
                    name
                } else {
                    media_type
                };
                Ok(Self::from_name(name))
            }
        }
    }

    /// Resolve a [`Format`] from a HTTP `Content-Type` header
    pub fn from_content_type<S: AsRef<str>>(string: S) -> Result<Self> {
        let content_type = string.as_ref();
        // Strip suffixes like "; charset=utf-8" from content type
        let media_type = content_type
            .split(';')
            .next()
            .unwrap_or(content_type)
            .trim();
        Format::from_media_type(media_type)
    }

    /// Get the media type of the format
    pub fn media_type(&self) -> String {
        // This is home grown implementation avoids depending on the `mime_guess`
        // crate for no other reason that adding a dependency. That may be reviewed in the future.
        use Format::*;
        match self {
            AtProtoJson => "application/json".to_string(),
            Automerge => "application/automerge".to_string(),
            Cbor => "application/cbor".to_string(),
            CborZstd => "application/cbor+zstd".to_string(),
            Json => "application/json".to_string(),
            JsonZip => "application/json+zip".to_string(),
            JsonLd => "application/ld+json".to_string(),
            MiraJsonLd => "application/ld+json".to_string(),
            OxaJson => "application/vnd.oxa+json".to_string(),
            OxaYaml => "application/vnd.oxa+yaml".to_string(),
            Tiptap => "application/json".to_string(),
            Yaml => "application/yaml".to_string(),
            Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string(),
            Xls => "application/vnd.ms-excel".to_string(),
            Ods => "application/vnd.oasis.opendocument.spreadsheet".to_string(),
            Email => "text/html".to_string(),
            Jats => "text/jats+xml".to_string(),
            Tei => "application/tei+xml".to_string(),
            Markdown => "text/markdown".to_string(),
            Mjml => "text/mjml".to_string(),
            Text => "text/plain".to_string(),
            Cytoscape => "application/vnd.cytoscape.v3+json".to_string(),
            Echarts => "application/vnd.apache.echarts+json".to_string(),
            Mermaid => "text/vnd.mermaid".to_string(),
            Plotly => "application/vnd.plotly.v1+json".to_string(),
            VegaLite => "application/vnd.vegalite.v5+json".to_string(),
            _ => {
                if self.is_audio() {
                    format!("audio/{}", self.extension())
                } else if self.is_image() {
                    format!("image/{}", self.extension())
                } else if self.is_video() {
                    format!("video/{}", self.extension())
                } else if self.is_binary() {
                    format!("application/{}", self.extension())
                } else {
                    format!("text/{}", self.extension())
                }
            }
        }
    }

    /// Get the default file name extension for a format
    pub fn extension(&self) -> String {
        use Format::*;
        match self {
            Jats => "jats.xml".to_string(),
            Tei => "tei.xml".to_string(),
            MiraJsonLd => "mira.jsonld".to_string(),
            OxaJson => "oxa.json".to_string(),
            OxaYaml => "oxa.yaml".to_string(),
            _ => self.to_string(),
        }
    }
}

impl FromStr for Format {
    type Err = Report;

    fn from_str(name: &str) -> Result<Self> {
        Ok(Format::from_name(name))
    }
}

impl Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Format::*;
        f.write_str(match self {
            Aac => "aac",
            Arrow => "arrow",
            AtProtoJson => "atproto.json",
            AsciiMath => "asciimath",
            Automerge => "automerge",
            Avi => "avi",
            Bash => "bash",
            Bibtex => "bibtex",
            Cbor => "cbor",
            CborZstd => "czst",
            Cff => "cff",
            Csl => "csl",
            Css => "css",
            Csv => "csv",
            Cypher => "cypher",
            Cytoscape => "cytoscape",
            Debug => "debug",
            Directory => "directory",
            Docx => "docx",
            Dom => "dom.html",
            Dot => "dot",
            Echarts => "echarts",
            Email => "email.html",
            Flac => "flac",
            GDocx => "gdocx",
            M365Docx => "m365docx",
            Gif => "gif",
            Html => "html",
            Ipynb => "ipynb",
            Jats => "jats",
            JavaScript => "js",
            Jinja => "jinja",
            Jpeg => "jpeg",
            Json => "json",
            Json5 => "json5",
            JsonLd => "jsonld",
            MiraJsonLd => "mira.jsonld",
            JsonZip => "json.zip",
            Koenig => "koenig",
            Julia => "julia",
            Latex => "latex",
            Lexical => "lexical",
            Llmd => "llmd",
            Markdown => "md",
            Matlab => "matlab",
            Meca => "meca",
            Mermaid => "mermaid",
            Mjml => "mjml",
            Mkv => "mkv",
            Mov => "mov",
            Mp3 => "mp3",
            Mp4 => "mp4",
            Myst => "myst",
            Nextflow => "nf",
            Ods => "ods",
            Odt => "odt",
            Ogg => "ogg",
            OxaJson => "oxa",
            OxaYaml => "oxa.yaml",
            Ogv => "ogv",
            Pandoc => "pandoc",
            Parquet => "parquet",
            Pdf => "pdf",
            Plotly => "plotly",
            PmcOa => "pmcoa",
            Png => "png",
            Python => "python",
            Qmd => "qmd",
            R => "r",
            Rhai => "rhai",
            Rnw => "rnw",
            Rust => "rs",
            Shell => "shell",
            Smd => "smd",
            Snakemake => "smk",
            Sql => "sql",
            Svg => "svg",
            Swb => "swb",
            Tailwind => "tailwind",
            Tei => "tei",
            Tex => "tex",
            Text => "text",
            Tiptap => "tiptap",
            Toml => "toml",
            Tsv => "tsv",
            TypeScript => "ts",
            VegaLite => "vegalite",
            Wav => "wav",
            WebM => "webm",
            WebP => "webp",
            Wmv => "wmv",
            Xls => "xls",
            Xlsx => "xlsx",
            Yaml => "yaml",
            Other(name) => name,
            Unknown => "unknown",
        })
    }
}

#[cfg(test)]
mod test {
    use strum::IntoEnumIterator;

    use super::*;

    #[test]
    fn from_url() {
        assert_eq!(Format::from_url("Python"), Format::Python);
        assert_eq!(Format::from_url("python"), Format::Python);
        assert_eq!(Format::from_url("Py"), Format::Python);
        assert_eq!(Format::from_url("py"), Format::Python);
        assert_eq!(Format::from_url("script.pyw"), Format::Python);
        assert_eq!(Format::from_url("analysis.ts"), Format::TypeScript);
        assert_eq!(Format::from_url("analysis.rs"), Format::Rust);
        assert_eq!(Format::from_url("analysis.jl"), Format::Julia);
        assert_eq!(Format::from_url("analysis.m"), Format::Matlab);
        assert_eq!(Format::from_url("Snakefile"), Format::Snakemake);
        assert_eq!(Format::from_url("nextflow.config"), Format::Nextflow);

        assert_eq!(Format::from_url("cborZstd"), Format::CborZstd);
        assert_eq!(Format::from_url("cborzstd"), Format::CborZstd);

        assert_eq!(Format::from_url("mp3"), Format::Mp3);

        assert_eq!(Format::from_url("file.avi"), Format::Avi);

        assert_eq!(Format::from_url("https://example.org/cat.mp4"), Format::Mp4);
        assert_eq!(Format::from_url("document.oxa.json"), Format::OxaJson);
        assert_eq!(Format::from_url("document.oxa.yaml"), Format::OxaYaml);
        assert_eq!(Format::from_url("document.oxa.yml"), Format::OxaYaml);
        assert_eq!(Format::from_url("document.mira.json"), Format::MiraJsonLd);
        assert_eq!(Format::from_url("document.mira.jsonld"), Format::MiraJsonLd);
        assert_eq!(Format::from_url("paper.tei.xml"), Format::Tei);
        assert_eq!(Format::from_url("paper.tei.xml.gz"), Format::Tei);

        assert_eq!(
            Format::from_url("file.foo"),
            Format::Other("foo".to_string())
        );
        assert_eq!(Format::from_url("foo"), Format::Other("foo".to_string()));
    }

    #[test]
    fn from_content_type() -> Result<()> {
        // Test basic content types
        assert_eq!(Format::from_content_type("application/json")?, Format::Json);
        assert_eq!(Format::from_content_type("text/plain")?, Format::Text);
        assert_eq!(
            Format::from_content_type("text/markdown")?,
            Format::Markdown
        );
        assert_eq!(Format::from_content_type("text/jats+xml")?, Format::Jats);

        // Test content types with charset suffix
        assert_eq!(
            Format::from_content_type("application/json; charset=utf-8")?,
            Format::Json
        );
        assert_eq!(
            Format::from_content_type("text/plain; charset=UTF-8")?,
            Format::Text
        );
        assert_eq!(
            Format::from_content_type("text/html; charset=utf-8")?,
            Format::Html
        );

        // Test content types with multiple parameters
        assert_eq!(
            Format::from_content_type("text/html; charset=utf-8; boundary=something")?,
            Format::Html
        );

        // Test content types with no space after semicolon
        assert_eq!(
            Format::from_content_type("text/html;charset=utf-8")?,
            Format::Html
        );
        assert_eq!(
            Format::from_content_type("application/json;charset=UTF-8")?,
            Format::Json
        );

        // Test edge cases
        assert_eq!(Format::from_content_type("text/html;")?, Format::Html);
        assert_eq!(
            Format::from_content_type("  text/html  ; charset=utf-8")?,
            Format::Html
        );

        // Test unknown content types
        assert_eq!(
            Format::from_content_type("application/octet-stream")?,
            Format::Other("octet-stream".to_string())
        );
        assert_eq!(Format::from_content_type("application/pdf")?, Format::Pdf);

        Ok(())
    }

    #[test]
    fn mira_jsonld_format_metadata() {
        assert_eq!(Format::from_name("mira"), Format::MiraJsonLd);
        assert_eq!(Format::from_name("mira-jsonld"), Format::MiraJsonLd);
        assert_eq!(Format::MiraJsonLd.name(), "MIRA JSON-LD");
        assert_eq!(Format::MiraJsonLd.extension(), "mira.jsonld");
        assert_eq!(Format::MiraJsonLd.media_type(), "application/ld+json");
    }

    #[test]
    fn from_media_type() -> Result<()> {
        // Test cases: (mime_type, expected_format)
        let test_cases = vec![
            // Explicit mappings where Format::from_name wouldn't match
            ("application/cbor+zstd", Format::CborZstd),
            ("application/json+zip", Format::JsonZip),
            ("application/ld+json", Format::JsonLd),
            ("application/vnd.oxa+json", Format::OxaJson),
            ("application/vnd.oxa+yaml", Format::OxaYaml),
            ("application/vnd.citationstyles.csl+json", Format::Csl),
            ("application/vnd.ms-excel", Format::Xls),
            (
                "application/vnd.oasis.opendocument.spreadsheet",
                Format::Ods,
            ),
            (
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                Format::Xlsx,
            ),
            ("audio/mp4", Format::Aac),
            ("audio/mpeg", Format::Mp3),
            ("image/jpeg", Format::Jpeg),
            ("image/svg+xml", Format::Svg),
            ("text/jats+xml", Format::Jats),
            ("application/tei+xml", Format::Tei),
            ("text/plain", Format::Text),
            ("video/quicktime", Format::Mov),
            ("video/x-msvideo", Format::Avi),
            // Fallback cases that should work via Format::from_name
            ("application/cbor", Format::Cbor),
            ("application/json", Format::Json),
            ("application/yaml", Format::Yaml),
            ("text/markdown", Format::Markdown),
            ("text/html", Format::Html),
            ("image/png", Format::Png),
            ("image/gif", Format::Gif),
            ("image/webp", Format::WebP),
            ("audio/wav", Format::Wav),
            ("audio/ogg", Format::Ogg),
            ("audio/aac", Format::Aac),
            ("audio/flac", Format::Flac),
            ("video/mp4", Format::Mp4),
            ("video/webm", Format::WebM),
            ("video/avi", Format::Avi),
        ];

        for (mime_type, expected) in test_cases {
            let result = Format::from_media_type(mime_type)?;
            assert_eq!(
                result, expected,
                "Failed for mime type '{}': expected {:?}, got {:?}",
                mime_type, expected, result
            );
        }

        Ok(())
    }

    #[test]
    fn code_formats() {
        let code_formats = [
            Format::Bash,
            Format::Shell,
            Format::JavaScript,
            Format::TypeScript,
            Format::Jinja,
            Format::Python,
            Format::R,
            Format::Rhai,
            Format::Rust,
            Format::Julia,
            Format::Matlab,
            Format::Snakemake,
            Format::Nextflow,
            Format::Cypher,
            Format::Sql,
            Format::Dot,
            Format::Mermaid,
            Format::Tailwind,
            Format::Css,
        ];

        for format in code_formats {
            assert!(format.is_code(), "{format} should be code");
        }

        assert!(!Format::Markdown.is_code());
        assert!(!Format::Csv.is_code());
    }

    #[test]
    fn datatable_formats() {
        let datatable_formats = [
            Format::Csv,
            Format::Tsv,
            Format::Parquet,
            Format::Arrow,
            Format::Xlsx,
            Format::Xls,
            Format::Ods,
        ];

        for format in datatable_formats {
            assert!(format.is_datatable(), "{format} should be datatable");
        }

        assert!(!Format::Json.is_datatable());
        assert!(!Format::Python.is_datatable());
    }

    #[test]
    fn roundtrip() -> Result<()> {
        for format in Format::iter() {
            assert_eq!(format, Format::from_str(&format.to_string())?)
        }

        Ok(())
    }
}
