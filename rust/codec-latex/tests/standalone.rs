use stencila_codec::{
    Codec, DecodeOptions, EncodeOptions,
    eyre::{Result, bail},
    stencila_schema::{
        Article, Block, Node,
        shortcuts::{img, p},
    },
};
use stencila_codec_latex::LatexCodec;
use tempfile::tempdir;

#[tokio::test]
async fn authored_preamble_precedes_generated_commands() -> Result<()> {
    let source = r"\documentclass{article}
\title{Example}
\begin{document}
Body
\end{document}
";
    let (node, _) = LatexCodec.from_str(source, None).await?;
    let dir = tempdir()?;
    let path = dir.path().join("result.tex");
    LatexCodec.to_path(&node, &path, None).await?;
    assert_eq!(std::fs::read_to_string(path)?, source);

    let source = r"% Based on \documentclass{book}
\documentclass[11pt]{article}
\begin{document}
See \ref{sec:intro}.
\end{document}";
    let (node, _) = LatexCodec.from_str(source, None).await?;
    let (latex, _) = LatexCodec
        .to_string(
            &node,
            Some(EncodeOptions {
                standalone: Some(true),
                ..Default::default()
            }),
        )
        .await?;
    assert!(
        latex.starts_with("% Based on \\documentclass{book}\n\\documentclass[11pt]{article}\n")
    );
    assert!(latex.contains(r"\usepackage{hyperref}"));
    Ok(())
}

#[tokio::test]
async fn fine_roundtrip_keeps_authors_abstract_and_explicit_labels() -> Result<()> {
    if which::which("pandoc").is_err() {
        return Ok(());
    }
    let source = r"\documentclass{article}
\title{Example}
\author{Ada Lovelace \and Jane Doe}
\begin{document}
\maketitle
\begin{abstract}
First paragraph.

Second \emph{paragraph}.
\end{abstract}
\section{Intro}\label{sec:myid}
See \ref{sec:myid} and \autoref{sec:myid}.
\section{Other}
More text.

\label{sec:before}
\subsection{Details}
\end{document}";
    let (node, _) = LatexCodec
        .from_str(
            source,
            Some(DecodeOptions {
                coarse: Some(false),
                ..Default::default()
            }),
        )
        .await?;
    let Node::Article(article) = &node else {
        bail!("Expected article")
    };
    let [
        Block::Heading(first),
        _,
        Block::Heading(second),
        _,
        Block::Heading(third),
    ] = article.content.as_slice()
    else {
        bail!("Expected sections")
    };
    assert_eq!(first.id.as_deref(), Some("sec:myid"));
    assert!(second.id.is_none());
    assert_eq!(third.id.as_deref(), Some("sec:before"));
    assert_eq!(article.r#abstract.as_ref().map(Vec::len), Some(2));
    for tool in [None, Some("pandoc")] {
        let (output, _) = LatexCodec
            .to_string(
                &node,
                Some(EncodeOptions {
                    standalone: Some(true),
                    tool: tool.map(String::from),
                    ..Default::default()
                }),
            )
            .await?;
        assert!(output.contains(r"\author{Ada Lovelace \and Jane Doe}"));
        assert_eq!(output.matches(r"\begin{abstract}").count(), 1);
        assert!(output.contains("First paragraph."));
        assert!(output.contains(r"Second \emph{paragraph}."));
        assert!(output.contains(r"\label{sec:myid}"));
        assert!(output.contains(r"\ref{sec:myid} and \autoref{sec:myid}"));
    }
    Ok(())
}

#[tokio::test]
async fn fine_roundtrip_retains_bibtex_style_and_sources() -> Result<()> {
    if which::which("pandoc").is_err() {
        return Ok(());
    }
    let source = r"\documentclass{article}
\usepackage{natbib}
\begin{document}
\citet{one} and \citep[p. 2]{two}.
\bibliographystyle{plainnat}
\bibliography{first,second}
\end{document}";
    let (node, _) = LatexCodec
        .from_str(
            source,
            Some(DecodeOptions {
                coarse: Some(false),
                ..Default::default()
            }),
        )
        .await?;
    let (latex, _) = LatexCodec
        .to_string(
            &node,
            Some(EncodeOptions {
                standalone: Some(true),
                ..Default::default()
            }),
        )
        .await?;
    assert!(latex.contains(r"\usepackage{natbib}"));
    assert!(latex.contains(r"\bibliographystyle{plainnat}"));
    assert!(latex.contains(r"\bibliography{first,second}"));
    Ok(())
}

#[tokio::test]
async fn both_writers_extract_and_track_images() -> Result<()> {
    let dir = tempdir()?;
    let node = Node::Article(Article {
        content: vec![p([img(
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAMCAIAAADkharWAAAAF0lEQVR4nGNkYPjPQApgIkn1qIYRpAEAZLEBF1xzSw4AAAAASUVORK5CYII=",
        )])],
        ..Default::default()
    });
    for tool in [None, Some("pandoc")] {
        if tool.is_some() && which::which("pandoc").is_err() {
            continue;
        }
        let path = dir
            .path()
            .join(tool.unwrap_or("native"))
            .with_extension("tex");
        let info = LatexCodec
            .to_path(
                &node,
                &path,
                Some(EncodeOptions {
                    tool: tool.map(String::from),
                    ..Default::default()
                }),
            )
            .await?;
        let output = std::fs::read_to_string(&path)?;
        let [asset] = info.assets.as_slice() else {
            bail!("Expected one extracted image")
        };
        assert!(asset.path.starts_with(path.with_extension("media")));
        let relative = asset
            .path
            .strip_prefix(dir.path())?
            .to_string_lossy()
            .replace('\\', "/");
        assert!(std::fs::read(&asset.path)?.starts_with(b"\x89PNG"));
        assert!(output.contains(r"\includegraphics"));
        assert!(output.contains(&relative));
        assert!(!output.contains("data:image"));
    }
    Ok(())
}
