use std::path::Path;

use stencila_codec::{
    Codec, EncodeInfo, EncodeOptions, async_trait, eyre::Result, stencila_format::Format,
    stencila_schema::Node,
};
use stencila_codec_dom::DomCodec;
use stencila_codec_latex::LatexCodec;
use stencila_convert::{html_to_pdf, latex_to_pdf};

/// A codec for PDF
pub struct PdfCodec;

#[async_trait]
impl Codec for PdfCodec {
    fn name(&self) -> &str {
        "pdf"
    }

    fn supports_from_format(&self, _format: &Format) -> bool {
        false
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Pdf)
    }

    fn supports_from_string(&self) -> bool {
        false
    }

    fn supports_to_string(&self) -> bool {
        false
    }

    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let options = options.unwrap_or_default();

        let tool = options.tool.as_deref().unwrap_or("browser");
        if matches!(tool, "xelatex" | "latex") {
            // Encode to PDF via LaTeX
            let (latex, info) = LatexCodec
                .to_string(
                    node,
                    Some(EncodeOptions {
                        standalone: Some(true),
                        render: Some(true),
                        // Indicate that the LaTeX should be generated for PDF as final
                        // destination format
                        format: Some(Format::Pdf),
                        ..options
                    }),
                )
                .await?;

            latex_to_pdf(&latex, path).await?;

            Ok(info)
        } else {
            // Encode to PDF via HTML
            let (html, info) = DomCodec
                .to_string(
                    node,
                    Some(EncodeOptions {
                        // Standalone so that necessary JS and CSS is loaded
                        standalone: Some(true),
                        // Use static view in support of syntax highlighting,
                        // visualizations etc
                        view: Some("static".into()),
                        // Embed any media files. This is necessary because the
                        // browser will not fetch local resources when generating
                        // the PDF
                        embed_media: Some(true),
                        ..options
                    }),
                )
                .await?;

            html_to_pdf(&html, path)?;

            Ok(info)
        }
    }
}
