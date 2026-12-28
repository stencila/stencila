use stencila_codec::{
    Codec, DecodeOptions, EncodeOptions,
    eyre::{Result, bail},
    stencila_schema::{
        Article, Block, Inline, Node,
        shortcuts::{em, t},
    },
};
use stencila_codec_latex::LatexCodec;

async fn article(source: &str, options: Option<DecodeOptions>) -> Result<Article> {
    let (Node::Article(article), _) = LatexCodec.from_str(source, options).await? else {
        bail!("Expected an article");
    };
    Ok(article)
}

#[tokio::test]
async fn nested_arguments_stay_intact() -> Result<()> {
    let source = r"\title{A \emph{nested} title}
\section{Use \emph{fast} models}\label{sec:fast}
\expr{len({'a':1})}";
    let decoded = article(source, None).await?;
    assert_eq!(
        decoded.title,
        Some(vec![t("A "), em([t("nested")]), t(" title")])
    );
    let [
        Block::RawBlock(_),
        Block::Heading(heading),
        Block::InlinesBlock(inlines),
    ] = decoded.content.as_slice()
    else {
        bail!("Expected heading and expression");
    };
    assert_eq!(heading.id.as_deref(), Some("sec:fast"));
    let [Inline::CodeExpression(expr)] = inlines.content.as_slice() else {
        bail!("Missing expression")
    };
    assert_eq!(expr.code.as_str(), "len({'a':1})");
    let (output, _) = LatexCodec.to_string(&Node::Article(decoded), None).await?;
    assert!(output.contains(r"\section{Use \emph{fast} models}"));
    Ok(())
}

#[tokio::test]
async fn comments_and_verbatim_are_literal() -> Result<()> {
    let source = r"% \title{Old}
\title{Active}
\author{Jane Doe\thanks{Institute X} \and Sam White}
Text % \input{draft}
Next line. \verb|\expr{0}|
\begin{verbatim}
\expr{1+2}
\end{verbatim}
";
    let decoded = article(source, None).await?;
    assert_eq!(decoded.title, Some(vec![t("Active")]));
    assert_eq!(
        decoded.authors,
        Some(vec!["Jane Doe".parse()?, "Sam White".parse()?])
    );
    assert!(matches!(decoded.content.as_slice(), [Block::RawBlock(_)]));
    let (rendered, _) = LatexCodec
        .to_string(
            &Node::Article(decoded),
            Some(EncodeOptions {
                render: Some(true),
                ..Default::default()
            }),
        )
        .await?;
    assert_eq!(rendered, source);
    Ok(())
}

#[tokio::test]
async fn commands_and_environments_have_exact_boundaries() -> Result<()> {
    let decoded = article(
        r"\appendixname
\input{../chapters/intro}
\begin{if}{x}
% \end{if}
\begin{if}{y}
Inner
\end{if}
Outer
\end{if}",
        None,
    )
    .await?;
    let [
        Block::RawBlock(raw),
        Block::IncludeBlock(include),
        Block::IfBlock(outer),
    ] = decoded.content.as_slice()
    else {
        bail!("Expected raw macro, input and outer conditional");
    };
    assert_eq!(raw.content.as_str(), "\\appendixname\n");
    assert_eq!(include.source, "../chapters/intro.tex");
    let [clause] = outer.clauses.as_slice() else {
        bail!("Missing outer clause")
    };
    assert!(matches!(
        clause.content.as_slice(),
        [Block::RawBlock(_), Block::IfBlock(_), Block::RawBlock(_)]
    ));
    Ok(())
}

#[tokio::test]
async fn wrapping_uses_literal_names_and_respects_manual_islands() -> Result<()> {
    let source = r"\begin{figure}plain\end{figure}
\begin{figure*}
% comment
\label{fig:auto}
\end{figure*}
\begin{island}[fig:manual]
% comment
\begin{figure*}manual\end{figure*}
\end{island}";
    let decoded = article(
        source,
        Some(DecodeOptions {
            island_wrap: vec!["figure*".into()],
            ..Default::default()
        }),
    )
    .await?;
    let [
        Block::RawBlock(_),
        Block::Island(auto),
        Block::Island(manual),
    ] = decoded.content.as_slice()
    else {
        bail!("Expected a plain figure and two islands");
    };
    assert_eq!(auto.is_automatic, Some(true));
    assert_eq!(auto.id.as_deref(), Some("fig:auto"));
    assert_eq!(manual.id.as_deref(), Some("fig:manual"));
    assert!(matches!(manual.content.as_slice(), [Block::RawBlock(_)]));
    Ok(())
}

fn fine() -> Option<DecodeOptions> {
    Some(DecodeOptions {
        coarse: Some(false),
        ..Default::default()
    })
}

#[tokio::test]
async fn fine_decoding_preserves_executable_nodes_and_islands() -> Result<()> {
    if which::which("pandoc").is_err() {
        return Ok(());
    }
    let source = r"\begin{verbatim}
\expr{1+2}
\end{verbatim}
\begin{island}[fig:one,style=custom]
Inside \expr{len({'a':1})}.
\begin{chunk}[python,id=one,hide,echo]
print(1)
\end{chunk}
\end{island}";
    let decoded = article(source, fine()).await?;
    let [Block::CodeBlock(literal), Block::Island(island)] = decoded.content.as_slice() else {
        bail!("Expected literal code and island");
    };
    assert_eq!(literal.code.as_str(), r"\expr{1+2}");
    assert_eq!(island.id.as_deref(), Some("fig:one"));
    assert_eq!(island.style.as_deref(), Some("custom"));
    let [Block::Paragraph(para), Block::CodeChunk(chunk)] = island.content.as_slice() else {
        bail!("Missing island content");
    };
    let [_, Inline::CodeExpression(expr), _] = para.content.as_slice() else {
        bail!("Missing expression")
    };
    assert_eq!(expr.code.as_str(), "len({'a':1})");
    assert_eq!(chunk.programming_language.as_deref(), Some("python"));
    assert_eq!(chunk.id.as_deref(), Some("one"));
    assert_eq!(chunk.is_echoed, Some(true));
    assert_eq!(chunk.is_hidden, Some(true));
    assert_eq!(chunk.code.as_str(), "print(1)");
    Ok(())
}
