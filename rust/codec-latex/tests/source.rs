use stencila_codec::{
    Codec,
    eyre::{Result, bail},
    stencila_schema::{Block, Node},
};
use stencila_codec_latex::LatexCodec;

async fn resave(source: &str) -> Result<String> {
    let (node, _) = LatexCodec.from_str(source, None).await?;
    Ok(LatexCodec.to_string(&node, None).await?.0)
}

#[tokio::test]
async fn source_preserves_numbered_math_and_row_labels() -> Result<()> {
    let source = r"\begin{equation}
a = b \label{eq:one}
\end{equation}
\begin{equation}
x = y
\end{equation}
\begin{equation*}
c = d
\end{equation*}
\begin{align}
a &= b \label{eq:first}\\
c &= d \label{eq:second}
\end{align}
\begin{gather}
x = 2 \label{eq:gather}
\end{gather}
See \ref{eq:one} and \ref{eq:first}.";
    let output = resave(source).await?;
    assert_eq!(output.matches(r"\begin{equation}").count(), 2);
    assert!(output.contains(r"\begin{equation*}"));
    assert!(output.contains(r"a &= b \label{eq:first}\\"));
    assert!(output.contains(r"c &= d \label{eq:second}"));
    for id in ["one", "first", "second", "gather"] {
        assert_eq!(output.matches(&format!(r"\label{{eq:{id}}}")).count(), 1);
    }
    assert!(!output.contains(r"\["));
    Ok(())
}
#[tokio::test]
async fn citations_follow_the_document_package() -> Result<()> {
    let source = r"See \cite{smith} and \cite[p. 3]{a,b}.";
    assert_eq!(resave(source).await?, source);
    for source in [
        r"\usepackage{natbib}
\citet{smith} and \citep[see][p. 3]{a,b}.",
        r"\usepackage[style=authoryear]{biblatex}
\textcite{smith} and \parencite[see][p. 3]{a,b}.",
        r"\textcite{smith} and \parencite{jones}.",
    ] {
        assert_eq!(resave(source).await?, source);
    }
    Ok(())
}

#[tokio::test]
async fn bibliography_sources_and_print_options_survive() -> Result<()> {
    let source = r"\bibliography{first, second}
\printbibliography[title={Selected works}]
After.";
    let (node, _) = LatexCodec.from_str(source, None).await?;
    let Node::Article(article) = &node else {
        bail!("Expected an article")
    };
    let Some(bib) = &article.options.bibliography else {
        bail!("Missing bibliography")
    };
    assert_eq!(bib.source, "first.bib");
    assert!(
        article
            .options
            .compilation_messages
            .as_ref()
            .is_some_and(|messages| !messages.is_empty())
    );
    assert_eq!(LatexCodec.to_string(&node, None).await?.0, source);
    Ok(())
}

#[tokio::test]
async fn executable_source_keeps_visibility_and_id() -> Result<()> {
    let source = r"\begin{chunk}[python,id=test,echo,hide]
print(1)
\end{chunk}
\begin{chunk}[id=other,echo=false,hide=false]
x
\end{chunk}";
    let output = resave(source).await?;
    let (Node::Article(article), _) = LatexCodec.from_str(&output, None).await? else {
        bail!("Expected article")
    };
    let chunks = article
        .content
        .iter()
        .filter_map(|block| {
            if let Block::CodeChunk(chunk) = block {
                Some(chunk)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let [first, second] = chunks.as_slice() else {
        bail!("Expected two code chunks")
    };
    assert_eq!(first.id.as_deref(), Some("test"));
    assert_eq!(first.is_echoed, Some(true));
    assert_eq!(first.is_hidden, Some(true));
    assert_eq!(second.id.as_deref(), Some("other"));
    assert_eq!(second.is_echoed, Some(false));
    assert_eq!(second.is_hidden, Some(false));
    Ok(())
}

#[tokio::test]
async fn fine_biblatex_preserves_notes_and_print_directive() -> Result<()> {
    if which::which("pandoc").is_err() {
        return Ok(());
    }
    let source = r"\documentclass{article}
\usepackage{biblatex}
\addbibresource{refs.bib}
\begin{document}
See \parencite[see][p. 4]{a,b} and \textcite{jones}.
\printbibliography[title={Selected works}]
\end{document}";
    let (node, _) = LatexCodec
        .from_str(
            source,
            Some(stencila_codec::DecodeOptions {
                coarse: Some(false),
                ..Default::default()
            }),
        )
        .await?;
    let (output, _) = LatexCodec
        .to_string(
            &node,
            Some(stencila_codec::EncodeOptions {
                standalone: Some(true),
                ..Default::default()
            }),
        )
        .await?;
    assert!(output.contains(r"\addbibresource{refs.bib}"));
    assert!(output.contains(r"\parencite[see][p. 4]{a,b} and \textcite{jones}"));
    assert!(output.contains(r"\printbibliography[title={Selected works}]"));
    Ok(())
}
