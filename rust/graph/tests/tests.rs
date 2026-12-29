//! Focused graph integration tests for behavior that cannot be sufficiently
//! covered by workspace snapshot fixtures.
//!
//! Prefer extending an existing fixture, or adding a new fixture, before adding
//! tests here.

use std::{
    fs::{copy, write},
    path::{Path, PathBuf},
    process::Command,
};

use eyre::{OptionExt, Result, bail};
use stencila_codecs::{DecodeOptions, Format};
use stencila_graph::{
    Graph, GraphBuilder, GraphEdge, GraphEdgeKind, GraphProjectionOptions, GraphProjectionPreset,
    WorkspaceOptions, graph_from_node, graph_from_path, project_graph,
};
use stencila_schema::{
    Article, Author, Block, Citation, CodeChunk, ExecuteAction, Figure, GraphAction, GraphEvidence,
    GraphEvidenceKind, Inline, Link, Node, Paragraph, Reference, Section, Table, Text,
    WorktreeStatus,
};
use tempfile::tempdir;

#[tokio::test]
async fn decode_options_override_extension() -> Result<()> {
    let workspace = tempdir()?;
    write(
        workspace.path().join("report"),
        "# Extensionless\n\nDecoded.\n",
    )?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:extensionless".to_string()),
            decode_options: Some(DecodeOptions {
                format: Some(Format::Smd),
                ..Default::default()
            }),
            fail_on_decode_error: true,
            ..Default::default()
        }),
    )
    .await?;

    assert!(graph.nodes.iter().any(|node| node.id == "node:report#art_"));
    assert_graph_edge(&graph, "node:report#art_", "dir:.", GraphEdgeKind::PartOf);
    assert_no_graph_edge(
        &graph,
        "file:report",
        "node:report#art_",
        GraphEdgeKind::ConvertedInto,
    );

    Ok(())
}

#[tokio::test]
async fn snakemake_shell_script_and_static_analysis_merge_generation_evidence() -> Result<()> {
    let workspace = tempdir()?;
    write(
        workspace.path().join("Snakefile"),
        r#"rule download:
    input: "download.py"
    output: "penguins.csv"
    shell: "python download.py"
"#,
    )?;
    write(
        workspace.path().join("download.py"),
        "with open(\"penguins.csv\", \"w\") as output:\n    output.write(\"species\\nAdelie\\n\")\n",
    )?;
    write(workspace.path().join("penguins.csv"), "species\nAdelie\n")?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            analyze_environment: false,
            analyze_astra: false,
            include_c2pa: false,
            source_metadata: false,
            git_file_authors: false,
            ..Default::default()
        }),
    )
    .await?;

    let script_output = graph
        .edges
        .iter()
        .find(|edge| {
            edge.source == "code:download.py"
                && edge.target == "datatable:penguins.csv"
                && edge.kind == GraphEdgeKind::Generated
        })
        .ok_or_eyre("missing script-to-output generation edge")?;
    let evidence = script_output
        .options
        .evidence
        .as_deref()
        .ok_or_eyre("missing script-to-output evidence")?;
    assert_eq!(evidence.len(), 2);

    let declared = evidence
        .iter()
        .find(|evidence| evidence.kind == GraphEvidenceKind::Declared)
        .ok_or_eyre("missing Snakefile declaration evidence")?;
    let declared_location = declared
        .code_location
        .as_ref()
        .ok_or_eyre("missing Snakefile declaration location")?;
    assert_eq!(declared_location.source.as_deref(), Some("Snakefile"));
    assert_eq!(declared_location.start_line, Some(3));

    let analyzed = evidence
        .iter()
        .find(|evidence| evidence.kind == GraphEvidenceKind::StaticAnalysis)
        .ok_or_eyre("missing Python static-analysis evidence")?;
    assert_eq!(
        analyzed
            .code_location
            .as_ref()
            .and_then(|location| location.source.as_deref()),
        Some("download.py")
    );

    let workflow_output = graph
        .edges
        .iter()
        .find(|edge| {
            edge.source == "workflow-unit:Snakefile:download"
                && edge.target == "datatable:penguins.csv"
                && edge.kind == GraphEdgeKind::Generated
        })
        .ok_or_eyre("missing workflow-to-output generation edge")?;
    let workflow_location = workflow_output
        .options
        .evidence
        .as_deref()
        .and_then(|evidence| evidence.first())
        .and_then(|evidence| evidence.code_location.as_ref())
        .ok_or_eyre("missing workflow output declaration location")?;
    assert_eq!(workflow_location.source.as_deref(), Some("Snakefile"));
    assert_eq!(workflow_location.start_line, Some(2));

    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workspace_graph_includes_c2pa_provenance_by_default() -> Result<()> {
    let workspace = tempdir()?;
    copy(
        content_credentials_fixture("ai-generated.png"),
        workspace.path().join("ai-generated.png"),
    )?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            source_metadata: false,
            ..Default::default()
        }),
    )
    .await?;

    let credential_id = graph
        .nodes
        .iter()
        .find_map(|node| {
            node.id
                .starts_with("credential:")
                .then_some(node.id.as_str())
        })
        .ok_or_eyre("missing credential node")?;

    let credential_edge = graph
        .edges
        .iter()
        .find(|edge| {
            edge.source == "image:ai-generated.png"
                && edge.target == credential_id
                && edge.kind == GraphEdgeKind::LinkedBy
        })
        .ok_or_eyre("missing credential binding edge")?;
    assert_edge_evidence(credential_edge, GraphEvidenceKind::Attested);

    let graph_json = serde_json::to_value(&graph)?;
    let raw_c2pa_details = graph_json
        .pointer("/edges")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .find_map(|edge| {
            edge["evidence"][0]["details"]
                .get("reader")
                .map(|_| edge["evidence"][0]["details"].clone())
        })
        .ok_or_eyre("missing raw C2PA reader JSON in edge evidence")?;
    assert_eq!(raw_c2pa_details["assetNodeId"], "image:ai-generated.png");
    assert!(
        raw_c2pa_details.get("assetPath").is_none(),
        "C2PA graph evidence should not expose absolute asset paths"
    );
    assert!(
        raw_c2pa_details.get("manifestPath").is_none(),
        "C2PA graph evidence should not expose absolute manifest paths"
    );
    assert!(
        !serde_json::to_string(&graph)?.contains(workspace.path().to_string_lossy().as_ref()),
        "workspace graphs should not contain local absolute paths from C2PA inspection"
    );

    let graph_without_c2pa = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            include_c2pa: false,
            source_metadata: false,
            ..Default::default()
        }),
    )
    .await?;
    assert!(
        graph_without_c2pa
            .nodes
            .iter()
            .all(|node| !node.id.starts_with("credential:"))
    );

    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strict_c2pa_ignores_unsigned_embeddable_media_without_sidecar() -> Result<()> {
    let workspace = tempdir()?;
    copy(
        content_credentials_fixture("sample.png"),
        workspace.path().join("sample.png"),
    )?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            fail_on_c2pa_error: true,
            source_metadata: false,
            ..Default::default()
        }),
    )
    .await?;

    assert!(
        graph
            .nodes
            .iter()
            .all(|node| !node.id.starts_with("credential:"))
    );

    Ok(())
}

#[tokio::test]
async fn records_workspace_source_metadata_from_git() -> Result<()> {
    if !git_available() {
        return Ok(());
    }

    let workspace = tempdir()?;
    run_git(workspace.path(), ["init"])?;
    run_git(
        workspace.path(),
        ["config", "user.email", "test@example.org"],
    )?;
    run_git(workspace.path(), ["config", "user.name", "Test User"])?;

    write(workspace.path().join("analysis.py"), "x = 1\n")?;
    run_git(workspace.path(), ["add", "analysis.py"])?;
    run_git(workspace.path(), ["commit", "-m", "initial"])?;
    run_git(
        workspace.path(),
        [
            "remote",
            "add",
            "origin",
            "git@github.com:stencila/example.git",
        ],
    )?;
    let head = run_git(workspace.path(), ["rev-parse", "HEAD"])?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            ..Default::default()
        }),
    )
    .await?;

    assert_eq!(
        graph.options.repository.as_deref(),
        Some("https://github.com/stencila/example")
    );
    assert_eq!(graph.options.path.as_deref(), Some("."));
    assert_eq!(graph.options.commit.as_deref(), Some(head.as_str()));
    assert_eq!(graph.options.worktree_status, Some(WorktreeStatus::Clean));

    write(workspace.path().join("notes.txt"), "not tracked\n")?;
    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            ..Default::default()
        }),
    )
    .await?;
    assert_eq!(
        graph.options.worktree_status,
        Some(WorktreeStatus::Untracked)
    );

    std::fs::remove_file(workspace.path().join("notes.txt"))?;
    write(workspace.path().join("analysis.py"), "x = 2\n")?;
    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            ..Default::default()
        }),
    )
    .await?;
    assert_eq!(graph.options.commit.as_deref(), Some(head.as_str()));
    assert_eq!(graph.options.worktree_status, Some(WorktreeStatus::Dirty));

    Ok(())
}

#[tokio::test]
async fn records_file_git_authors_from_workspace_history() -> Result<()> {
    if !git_available() {
        return Ok(());
    }

    let workspace = tempdir()?;
    run_git(workspace.path(), ["init"])?;
    run_git(
        workspace.path(),
        ["config", "user.email", "committer@example.org"],
    )?;
    run_git(workspace.path(), ["config", "user.name", "Committer"])?;

    write(workspace.path().join("analysis.py"), "x = 1\n")?;
    write(workspace.path().join("data.csv"), "x\n1\n")?;
    write(workspace.path().join("notes.txt"), "first\n")?;
    write(workspace.path().join("plot.png"), b"")?;
    run_git(workspace.path(), ["add", "--", "."])?;
    run_git(
        workspace.path(),
        [
            "commit",
            "--author",
            "Alice Example <alice@example.org>",
            "-m",
            "add workspace files",
        ],
    )?;

    write(workspace.path().join("analysis.py"), "x = 2\n")?;
    write(workspace.path().join("notes.txt"), "second\n")?;
    run_git(workspace.path(), ["add", "--", "analysis.py", "notes.txt"])?;
    run_git(
        workspace.path(),
        [
            "commit",
            "--author",
            "Bob Example <bob@example.org>",
            "-m",
            "update text files",
        ],
    )?;

    write(workspace.path().join("draft.txt"), "untracked\n")?;
    let head = run_git(workspace.path(), ["rev-parse", "HEAD"])?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            include_c2pa: false,
            ..Default::default()
        }),
    )
    .await?;

    assert_eq!(
        graph_node_author_names(&graph, "file:notes.txt")?,
        vec!["Bob Example".to_string(), "Alice Example".to_string()]
    );
    assert_eq!(
        graph_node_author_emails(&graph, "file:notes.txt")?,
        vec![
            "bob@example.org".to_string(),
            "alice@example.org".to_string()
        ]
    );
    assert_eq!(
        graph_node_author_names(&graph, "code:analysis.py")?,
        vec!["Bob Example".to_string(), "Alice Example".to_string()]
    );
    assert_eq!(
        graph_node_author_names(&graph, "datatable:data.csv")?,
        vec!["Alice Example".to_string()]
    );
    assert_eq!(
        graph_node_author_names(&graph, "image:plot.png")?,
        vec!["Alice Example".to_string()]
    );
    assert!(graph_node_author_names(&graph, "file:draft.txt")?.is_empty());

    let graph_without_source_metadata = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            include_c2pa: false,
            source_metadata: false,
            ..Default::default()
        }),
    )
    .await?;
    assert!(graph_without_source_metadata.options.commit.is_none());
    assert_eq!(
        graph_node_author_names(&graph_without_source_metadata, "file:notes.txt")?,
        vec!["Bob Example".to_string(), "Alice Example".to_string()]
    );

    let graph_without_authors = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            decode: false,
            analyze_environment: false,
            include_c2pa: false,
            git_file_authors: false,
            ..Default::default()
        }),
    )
    .await?;
    assert_eq!(
        graph_without_authors.options.commit.as_deref(),
        Some(head.as_str())
    );
    assert!(graph_node_author_names(&graph_without_authors, "file:notes.txt")?.is_empty());

    Ok(())
}

#[test]
fn graph_from_node_preserves_source_metadata() -> Result<()> {
    let mut article = Article::new(vec![Block::Paragraph(Paragraph::new(vec![text(
        "metadata",
    )]))]);
    article.options.repository = Some("https://github.com/stencila/example".to_string());
    article.options.path = Some("docs/report.smd".to_string());
    article.options.commit = Some("0123456789abcdef0123456789abcdef01234567".to_string());
    article.options.worktree_status = Some(WorktreeStatus::Dirty);

    let graph = graph_from_node("fixture:source-metadata", &Node::Article(article))?;

    assert_eq!(
        graph.options.repository.as_deref(),
        Some("https://github.com/stencila/example")
    );
    assert_eq!(graph.options.path.as_deref(), Some("docs/report.smd"));
    assert_eq!(
        graph.options.commit.as_deref(),
        Some("0123456789abcdef0123456789abcdef01234567")
    );
    assert_eq!(graph.options.worktree_status, Some(WorktreeStatus::Dirty));

    Ok(())
}

#[test]
fn graph_from_node_records_document_policy_nodes_at_any_depth() -> Result<()> {
    let nested_table = Table::new(Vec::new());
    let nested_code = CodeChunk::new(String::from("plot()\n"));
    let inner_figure = Figure::new(vec![
        Block::Table(nested_table),
        Block::CodeChunk(nested_code),
    ]);
    let outer_figure = Figure::new(vec![Block::Figure(inner_figure)]);
    let section_code = CodeChunk::new(String::from("setup()\n"));
    let section = Section::new(vec![Block::CodeChunk(section_code)]);

    let graph = graph_from_node(
        "fixture:document-node-policy",
        &Node::Article(Article::new(vec![
            Block::Figure(outer_figure),
            Block::Section(section),
        ])),
    )?;

    assert_eq!(
        graph
            .nodes
            .iter()
            .filter(|node| matches!(node.node.as_ref(), Node::CodeChunk(..)))
            .count(),
        2
    );
    assert_eq!(
        graph
            .nodes
            .iter()
            .filter(|node| matches!(node.node.as_ref(), Node::Figure(..)))
            .count(),
        2
    );
    assert_eq!(
        graph
            .nodes
            .iter()
            .filter(|node| matches!(node.node.as_ref(), Node::Table(..)))
            .count(),
        1
    );
    assert!(
        graph
            .nodes
            .iter()
            .all(|node| !matches!(node.node.as_ref(), Node::Section(..))),
        "sections are not graph nodes yet"
    );

    assert!(edge_connects_node_kinds(
        &graph,
        GraphEdgeKind::PartOf,
        |node| matches!(node, Node::Table(..)),
        |node| matches!(node, Node::Figure(..))
    ));
    assert!(edge_connects_node_kinds(
        &graph,
        GraphEdgeKind::PartOf,
        |node| matches!(node, Node::Figure(..)),
        |node| matches!(node, Node::Figure(..))
    ));
    assert!(edge_connects_node_kinds(
        &graph,
        GraphEdgeKind::PartOf,
        |node| matches!(node, Node::CodeChunk(..)),
        |node| matches!(node, Node::Figure(..))
    ));
    assert!(edge_connects_node_kinds(
        &graph,
        GraphEdgeKind::PartOf,
        |node| matches!(node, Node::CodeChunk(..)),
        |node| matches!(node, Node::Article(..))
    ));

    Ok(())
}

#[tokio::test]
async fn escapes_delimiters_in_document_scopes() -> Result<()> {
    let workspace = tempdir()?;
    write(
        workspace.path().join("report#1:raw.smd"),
        "# Escaped\n\nDecoded.\n",
    )?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:escaped-document".to_string()),
            fail_on_decode_error: true,
            ..Default::default()
        }),
    )
    .await?;

    assert!(
        graph
            .nodes
            .iter()
            .any(|node| node.id == "node:report%231%3Araw.smd#art_")
    );
    assert_graph_edge(
        &graph,
        "node:report%231%3Araw.smd#art_",
        "dir:.",
        GraphEdgeKind::PartOf,
    );
    assert_no_graph_edge(
        &graph,
        "file:report%231%3Araw.smd",
        "node:report%231%3Araw.smd#art_",
        GraphEdgeKind::ConvertedInto,
    );

    Ok(())
}

#[test]
fn resolves_read_before_write_document_reactivity() -> Result<()> {
    let mut setup = CodeChunk::new(String::from("x = 1\n"));
    setup.id = Some("setup".to_string());
    setup.programming_language = Some("python".to_string());

    let mut update = CodeChunk::new(String::from("x = x + 1\n"));
    update.id = Some("update".to_string());
    update.programming_language = Some("python".to_string());

    let node = Node::Article(Article::new(vec![
        Block::CodeChunk(setup),
        Block::CodeChunk(update),
    ]));
    let graph = graph_from_node("fixture:read-before-write", &node)?;

    let setup_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("setup") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("setup chunk should be present")?;
    let update_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("update") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("update chunk should be present")?;
    let symbol_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::Variable(variable) if variable.name == "x" => Some(node.id.as_str()),
            _ => None,
        })
        .ok_or_eyre("symbol x should be present")?;

    assert_graph_edge(&graph, setup_id, symbol_id, GraphEdgeKind::Generated);
    assert_graph_edge(&graph, symbol_id, setup_id, GraphEdgeKind::PartOf);
    assert_graph_edge(&graph, symbol_id, update_id, GraphEdgeKind::UsedBy);
    assert_no_graph_edge(&graph, symbol_id, update_id, GraphEdgeKind::PartOf);

    Ok(())
}

#[test]
fn document_code_graph_keeps_only_assigned_variable_dependencies() -> Result<()> {
    let mut setup = CodeChunk::new(String::from("x = 1\n"));
    setup.id = Some("setup".to_string());
    setup.programming_language = Some("python".to_string());

    let mut analysis = CodeChunk::new(String::from("y = x + 1\nprint(round(y))\n"));
    analysis.id = Some("analysis".to_string());
    analysis.programming_language = Some("python".to_string());

    let node = Node::Article(Article::new(vec![
        Block::CodeChunk(setup),
        Block::CodeChunk(analysis),
    ]));
    let graph = graph_from_node("fixture:assigned-variable-dependencies", &node)?;

    let setup_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("setup") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("setup chunk should be present")?;
    let analysis_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("analysis") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("analysis chunk should be present")?;
    let x_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::Variable(variable) if variable.name == "x" => Some(node.id.as_str()),
            _ => None,
        })
        .ok_or_eyre("symbol x should be present")?;
    let y_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::Variable(variable) if variable.name == "y" => Some(node.id.as_str()),
            _ => None,
        })
        .ok_or_eyre("symbol y should be present")?;

    assert_graph_edge(&graph, setup_id, x_id, GraphEdgeKind::Generated);
    assert_graph_edge(&graph, x_id, setup_id, GraphEdgeKind::PartOf);
    assert_graph_edge(&graph, x_id, analysis_id, GraphEdgeKind::UsedBy);
    assert_no_graph_edge(&graph, x_id, analysis_id, GraphEdgeKind::PartOf);
    assert_graph_edge(&graph, x_id, y_id, GraphEdgeKind::DerivedInto);
    assert_graph_edge(&graph, y_id, analysis_id, GraphEdgeKind::PartOf);
    assert!(graph.nodes.iter().all(|node| {
        !matches!(
            node.node.as_ref(),
            Node::Function(function) if matches!(function.name.as_str(), "print" | "round")
        ) && !matches!(
            node.node.as_ref(),
            Node::Variable(variable) if matches!(variable.name.as_str(), "print" | "round")
        )
    }));

    Ok(())
}

#[test]
fn document_code_graph_links_prior_function_declarations() -> Result<()> {
    let mut setup = CodeChunk::new(String::from("def double(value):\n    return value * 2\n"));
    setup.id = Some("setup".to_string());
    setup.programming_language = Some("python".to_string());

    let mut analysis = CodeChunk::new(String::from("result = double(21)\n"));
    analysis.id = Some("analysis".to_string());
    analysis.programming_language = Some("python".to_string());

    let node = Node::Article(Article::new(vec![
        Block::CodeChunk(setup),
        Block::CodeChunk(analysis),
    ]));
    let graph = graph_from_node("fixture:function-declaration-dependencies", &node)?;

    let setup_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("setup") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("setup chunk should be present")?;
    let analysis_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("analysis") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("analysis chunk should be present")?;
    let function_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::Function(function) if function.name == "double" => Some(node.id.as_str()),
            _ => None,
        })
        .ok_or_eyre("function double should be present")?;

    assert_graph_edge(&graph, setup_id, function_id, GraphEdgeKind::Generated);
    assert_graph_edge(&graph, function_id, setup_id, GraphEdgeKind::PartOf);
    assert_graph_edge(&graph, function_id, analysis_id, GraphEdgeKind::UsedBy);
    assert!(graph.nodes.iter().all(|node| !matches!(
        node.node.as_ref(),
        Node::Variable(variable) if variable.name == "double"
    )));

    Ok(())
}

#[test]
fn contains_recorded_outputs_in_executable_nodes() -> Result<()> {
    let mut chunk = CodeChunk::new(String::from("print('done')\n"));
    chunk.id = Some("analysis".to_string());
    chunk.programming_language = Some("python".to_string());
    chunk.outputs = Some(vec![Node::String("done".to_string())]);

    let graph = graph_from_node(
        "fixture:recorded-output-containment",
        &Node::Article(Article::new(vec![Block::CodeChunk(chunk)])),
    )?;

    let chunk_id = graph
        .nodes
        .iter()
        .find_map(|node| match node.node.as_ref() {
            Node::CodeChunk(chunk) if chunk.id.as_deref() == Some("analysis") => {
                Some(node.id.as_str())
            }
            _ => None,
        })
        .ok_or_eyre("analysis chunk should be present")?;
    let output_id = graph
        .edges
        .iter()
        .find_map(|edge| {
            (edge.source == chunk_id && edge.kind == GraphEdgeKind::Generated)
                .then_some(edge.target.as_str())
        })
        .ok_or_eyre("analysis output should be generated")?;

    assert_graph_edge(&graph, output_id, chunk_id, GraphEdgeKind::PartOf);
    Ok(())
}

#[tokio::test]
async fn optionally_fails_on_invalid_environment_manifests() -> Result<()> {
    let workspace = tempdir()?;
    write(workspace.path().join("package.json"), "{ invalid json\n")?;

    graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:invalid-environment".to_string()),
            decode: false,
            ..Default::default()
        }),
    )
    .await?;

    let error = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:invalid-environment".to_string()),
            decode: false,
            fail_on_environment_error: true,
            ..Default::default()
        }),
    )
    .await
    .err()
    .ok_or_eyre("invalid manifest should be rejected in strict mode")?;

    assert!(
        error
            .to_string()
            .contains("unable to analyze environment file")
    );
    Ok(())
}

#[tokio::test]
async fn resolves_media_references_relative_to_document_file() -> Result<()> {
    let workspace = tempdir()?;
    std::fs::create_dir(workspace.path().join("assets"))?;
    std::fs::create_dir(workspace.path().join("docs"))?;
    std::fs::create_dir(workspace.path().join("docs/assets:raw"))?;
    write(workspace.path().join("assets/source.svg"), "<svg></svg>\n")?;
    write(
        workspace.path().join("docs/assets:raw/source#1% copy.svg"),
        "<svg></svg>\n",
    )?;
    write(
        workspace.path().join("docs/report.smd"),
        "# Report\n\n![](../assets/source.svg)\n\n![](assets:raw/source%231%25%20copy.svg)\n\n[source](../assets/source.svg)\n",
    )?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:document-relative-media".to_string()),
            fail_on_decode_error: true,
            ..Default::default()
        }),
    )
    .await?;

    let article_id = graph
        .nodes
        .iter()
        .find_map(|node| {
            matches!(node.node.as_ref(), Node::Article(..)).then_some(node.id.as_str())
        })
        .ok_or_eyre("decoded article should be present")?;

    assert_graph_edge(
        &graph,
        "image:assets/source.svg",
        article_id,
        GraphEdgeKind::LinkedBy,
    );
    assert_graph_edge(
        &graph,
        "image:docs/assets%3Araw/source%231%25%20copy.svg",
        article_id,
        GraphEdgeKind::LinkedBy,
    );
    let link_edge = graph
        .edges
        .iter()
        .find(|edge| {
            edge.source == "image:assets/source.svg"
                && edge.target == article_id
                && edge.kind == GraphEdgeKind::LinkedBy
        })
        .ok_or_eyre("workspace-relative media/link edge should exist")?;
    assert_edge_evidence(link_edge, GraphEvidenceKind::Declared);
    assert_eq!(link_edge.options.evidence.as_ref().map(Vec::len), Some(1));
    assert!(
        graph.nodes.iter().all(|node| {
            !(node.id.starts_with("node:")
                && matches!(
                    node.node.as_ref(),
                    Node::ImageObject(..) | Node::Link(..) | Node::Heading(..)
                ))
        }),
        "document syntax nodes should not be promoted to graph nodes"
    );

    let cite_view = project_graph(
        &graph,
        &GraphProjectionOptions {
            preset: GraphProjectionPreset::Cite,
            ..Default::default()
        },
    );
    assert!(
        cite_view
            .edges
            .iter()
            .all(|edge| edge.kind != GraphEdgeKind::LinkedBy),
        "local media/link references should stay out of cite projection"
    );

    let flow_view = project_graph(
        &graph,
        &GraphProjectionOptions {
            preset: GraphProjectionPreset::Flow,
            ..Default::default()
        },
    );
    assert!(
        flow_view.edges.iter().any(|edge| {
            edge.kind == GraphEdgeKind::LinkedBy
                && edge.source == "image:assets/source.svg"
                && edge.target == article_id
        }),
        "local media/link references should be visible in flow projection"
    );

    Ok(())
}

#[tokio::test]
async fn represents_media_files_as_media_objects() -> Result<()> {
    let workspace = tempdir()?;
    write(workspace.path().join("plot.png"), "not a real png\n")?;
    write(workspace.path().join("interview.mp3"), "not a real mp3\n")?;
    write(workspace.path().join("demo.mp4"), "not a real mp4\n")?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:media-files".to_string()),
            ..Default::default()
        }),
    )
    .await?;

    assert!(graph.nodes.iter().any(|node| {
        node.id == "image:plot.png"
            && matches!(
                node.node.as_ref(),
                Node::ImageObject(image)
                    if image.content_url == "plot.png"
                        && image.media_type.as_deref() == Some("image/png")
            )
    }));
    assert!(graph.nodes.iter().any(|node| {
        node.id == "audio:interview.mp3"
            && matches!(
                node.node.as_ref(),
                Node::AudioObject(audio)
                    if audio.content_url == "interview.mp3"
                        && audio.media_type.as_deref() == Some("audio/mp3")
            )
    }));
    assert!(graph.nodes.iter().any(|node| {
        node.id == "video:demo.mp4"
            && matches!(
                node.node.as_ref(),
                Node::VideoObject(video)
                    if video.content_url == "demo.mp4"
                        && video.media_type.as_deref() == Some("video/mp4")
            )
    }));

    Ok(())
}

#[tokio::test]
async fn resolves_code_literals_to_observed_code_files() -> Result<()> {
    let workspace = tempdir()?;
    write(
        workspace.path().join("analysis.py"),
        r#"
from pathlib import Path
source = Path("helper.py").read_text()
"#,
    )?;
    write(workspace.path().join("helper.py"), "VALUE = 1\n")?;

    let graph = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:observed-code-reference".to_string()),
            ..Default::default()
        }),
    )
    .await?;

    assert_graph_edge(
        &graph,
        "code:helper.py",
        "symbol:analysis.py:python:source",
        GraphEdgeKind::ReadBy,
    );
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| node.id == "file-ref:analysis.py:helper.py"),
        "observed code file should not also be represented as a synthetic file"
    );

    Ok(())
}

#[test]
fn adds_citation_and_external_link_provenance() -> Result<()> {
    let mut citation = Citation::new("smith2020".to_string());
    let mut reference = Reference::new();
    reference.id = Some("smith2020".to_string());
    reference.doi = Some("10.1234/example".to_string());
    citation.options.cites = Some(reference);

    let node = Node::Article(Article::new(vec![Block::Paragraph(Paragraph::new(vec![
        text("See "),
        Inline::Citation(citation),
        text(" and "),
        Inline::Link(Link::new(
            vec![text("data")],
            "https://example.org/data".to_string(),
        )),
        text("."),
    ]))]));

    let graph = graph_from_node("fixture:citation-link", &node)?;

    let citation_edge = graph
        .edges
        .iter()
        .find(|edge| edge.kind == GraphEdgeKind::CitedBy)
        .ok_or_eyre("citation edge should exist")?;
    let article_id = graph
        .nodes
        .iter()
        .find_map(|node| {
            matches!(node.node.as_ref(), Node::Article(..)).then_some(node.id.as_str())
        })
        .ok_or_eyre("article should be present")?;
    assert!(citation_edge.source == "reference:document#smith2020");
    assert_eq!(citation_edge.target, article_id);
    assert_edge_evidence(citation_edge, GraphEvidenceKind::Declared);
    assert_eq!(
        citation_edge.options.evidence.as_ref().map(Vec::len),
        Some(1)
    );

    let link_edge = graph
        .edges
        .iter()
        .find(|edge| {
            edge.kind == GraphEdgeKind::LinkedBy
                && edge.source == "resource:https%3A//example.org/data"
        })
        .ok_or_eyre("external link edge should exist")?;
    assert_eq!(link_edge.target, article_id);
    assert_edge_evidence(link_edge, GraphEvidenceKind::Declared);
    assert!(
        graph.nodes.iter().all(|node| {
            !(node.id.starts_with("node:")
                && matches!(
                    node.node.as_ref(),
                    Node::Citation(..) | Node::Link(..) | Node::Heading(..)
                ))
        }),
        "inline citation and link markers should not be graph nodes"
    );

    let cite_view = project_graph(
        &graph,
        &GraphProjectionOptions {
            preset: GraphProjectionPreset::Cite,
            ..Default::default()
        },
    );
    assert_eq!(cite_view.edges.len(), 2);
    assert!(cite_view.edges.iter().any(|edge| {
        edge.kind == GraphEdgeKind::CitedBy
            && edge.source == "reference:document#smith2020"
            && edge.target == article_id
    }));
    assert!(cite_view.edges.iter().any(|edge| {
        edge.kind == GraphEdgeKind::LinkedBy
            && edge.source == "resource:https%3A//example.org/data"
            && edge.target == article_id
    }));

    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn rejects_non_utf8_workspace_paths() -> Result<()> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};

    let workspace = tempdir()?;
    let name = OsString::from_vec(vec![b'r', b'e', b'p', b'o', b'r', b't', 0xff]);
    write(workspace.path().join(name), "not utf-8\n")?;

    let error = graph_from_path(
        workspace.path(),
        Some(WorkspaceOptions {
            subject: Some("fixture:non-utf8".to_string()),
            decode: false,
            ..Default::default()
        }),
    )
    .await
    .err()
    .ok_or_eyre("non-UTF-8 workspace path should be rejected")?;

    assert!(error.to_string().contains("UTF-8"));
    Ok(())
}

#[test]
fn builder_rejects_dangling_edges() -> Result<()> {
    let mut builder = GraphBuilder::new("test:graph");
    builder.add_schema_node("node:source", Node::String("source".to_string()));
    builder.add_edge("node:source", "node:missing", GraphEdgeKind::Generated);

    let error = builder
        .build()
        .err()
        .ok_or_eyre("graph build should reject dangling edge")?;

    assert!(error.to_string().contains("missing target node"));
    Ok(())
}

#[test]
fn builder_rejects_conflicting_nodes() -> Result<()> {
    let mut builder = GraphBuilder::new("test:graph");
    builder.add_schema_node("node:conflict", Node::String("first".to_string()));
    builder.add_schema_node("node:conflict", Node::String("second".to_string()));

    let error = builder
        .build()
        .err()
        .ok_or_eyre("graph build should reject conflicting nodes")?;

    assert!(error.to_string().contains("conflicting embedded nodes"));
    Ok(())
}

#[test]
fn builder_merges_edge_actions() -> Result<()> {
    let mut builder = GraphBuilder::new("test:graph");
    builder.add_schema_node("node:source", Node::String("source".to_string()));
    builder.add_schema_node("node:target", Node::String("target".to_string()));

    let mut action = ExecuteAction::new();
    action.id = Some("action:execute:test".to_string());
    let graph_action = GraphAction::ExecuteAction(action);

    builder.add_edge_with_actions(
        "node:source",
        "node:target",
        GraphEdgeKind::Generated,
        vec![graph_action.clone()],
    );
    builder.add_edge_with_actions(
        "node:source",
        "node:target",
        GraphEdgeKind::Generated,
        vec![graph_action],
    );

    let graph = builder.build()?;
    let edge = graph
        .edges
        .iter()
        .find(|edge| {
            edge.source == "node:source"
                && edge.target == "node:target"
                && edge.kind == GraphEdgeKind::Generated
        })
        .ok_or_eyre("merged edge should exist")?;

    assert_eq!(
        edge.options.actions.as_deref().map(|actions| actions.len()),
        Some(1)
    );
    Ok(())
}

#[test]
fn builder_merges_independent_evidence_and_deduplicates_identical_evidence() -> Result<()> {
    let mut builder = GraphBuilder::new("test:graph");
    builder.add_schema_node("node:source", Node::String("source".to_string()));
    builder.add_schema_node("node:target", Node::String("target".to_string()));
    let declared = GraphEvidence::new(GraphEvidenceKind::Declared);
    let analyzed = GraphEvidence::new(GraphEvidenceKind::StaticAnalysis);

    builder.add_edge_with_evidence(
        "node:source",
        "node:target",
        GraphEdgeKind::Generated,
        vec![declared.clone()],
    );
    builder.add_edge_with_evidence(
        "node:source",
        "node:target",
        GraphEdgeKind::Generated,
        vec![declared, analyzed],
    );

    let graph = builder.build()?;
    let evidence = graph.edges[0]
        .options
        .evidence
        .as_deref()
        .ok_or_eyre("merged evidence should exist")?;
    assert_eq!(evidence.len(), 2);
    assert_eq!(evidence[0].kind, GraphEvidenceKind::Declared);
    assert_eq!(evidence[1].kind, GraphEvidenceKind::StaticAnalysis);
    Ok(())
}

fn text(value: &str) -> Inline {
    Inline::Text(Text::new(value.into()))
}

fn assert_graph_edge(graph: &Graph, source: &str, target: &str, kind: GraphEdgeKind) {
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| edge.source == source && edge.target == target && edge.kind == kind),
        "missing edge {source} -> {target} ({kind})"
    );
}

fn assert_no_graph_edge(graph: &Graph, source: &str, target: &str, kind: GraphEdgeKind) {
    assert!(
        graph
            .edges
            .iter()
            .all(|edge| !(edge.source == source && edge.target == target && edge.kind == kind)),
        "unexpected edge {source} -> {target} ({kind})"
    );
}

fn edge_connects_node_kinds(
    graph: &Graph,
    kind: GraphEdgeKind,
    source_matches: impl Fn(&Node) -> bool,
    target_matches: impl Fn(&Node) -> bool,
) -> bool {
    graph.edges.iter().any(|edge| {
        if edge.kind != kind {
            return false;
        }

        let Some(source) = graph_node(graph, &edge.source) else {
            return false;
        };
        let Some(target) = graph_node(graph, &edge.target) else {
            return false;
        };

        source_matches(source) && target_matches(target)
    })
}

fn graph_node<'a>(graph: &'a Graph, id: &str) -> Option<&'a Node> {
    graph
        .nodes
        .iter()
        .find(|node| node.id == id)
        .map(|node| node.node.as_ref())
}

fn graph_node_author_names(graph: &Graph, id: &str) -> Result<Vec<String>> {
    graph_node_authors(graph, id).map(|authors| authors.iter().map(Author::name).collect())
}

fn graph_node_author_emails(graph: &Graph, id: &str) -> Result<Vec<String>> {
    graph_node_authors(graph, id).map(|authors| {
        authors
            .iter()
            .filter_map(|author| match author {
                Author::Person(person) => person.options.emails.as_ref()?.first().cloned(),
                _ => None,
            })
            .collect()
    })
}

fn graph_node_authors<'a>(graph: &'a Graph, id: &str) -> Result<&'a [Author]> {
    let node = graph_node(graph, id).ok_or_else(|| eyre::eyre!("missing graph node {id}"))?;
    Ok(match node {
        Node::AudioObject(node) => node.options.authors.as_deref(),
        Node::Datatable(node) => node.options.authors.as_deref(),
        Node::File(node) => node.options.authors.as_deref(),
        Node::ImageObject(node) => node.options.authors.as_deref(),
        Node::SoftwareSourceCode(node) => node.options.authors.as_deref(),
        Node::VideoObject(node) => node.options.authors.as_deref(),
        _ => None,
    }
    .unwrap_or(&[]))
}

fn assert_edge_evidence(edge: &GraphEdge, kind: GraphEvidenceKind) {
    assert!(
        edge.options
            .evidence
            .as_deref()
            .is_some_and(|evidence| evidence.iter().any(|evidence| evidence.kind == kind)),
        "edge {} -> {} ({}) should have {kind} evidence",
        edge.source,
        edge.target,
        edge.kind
    );
}

fn content_credentials_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("content-credentials/tests/fixtures")
        .join(name)
}

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn run_git<const N: usize>(repo: &Path, args: [&str; N]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("git command failed: {stderr}");
    }

    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}
