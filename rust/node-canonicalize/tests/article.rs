use eyre::{Result, bail};
use serde_json::json;

use stencila_node_canonicalize::canonicalize;
use stencila_schema::{Article, Author, Node, Person};

/// Article with no title will always fallback to having
/// its DOI derived from CBOR hash
#[tokio::test]
async fn cbor_hash() -> Result<()> {
    let mut article = Node::Article(Article {
        ..Default::default()
    });
    canonicalize(&mut article).await?;

    if let Node::Article(Article { doi: Some(doi), .. }) = article {
        assert!(doi.starts_with("10.0000/stencila."))
    } else {
        bail!("No DOI")
    };

    Ok(())
}

/// Article with authors having affiliations should have RORs canonicalized
/// even if they have an ORCID
#[tokio::test]
async fn canonicalizes_affiliations_locally() -> Result<()> {
    let mut article = serde_json::from_value(json!({
        "type": "Article",
        "doi": "10.1101/2023.12.31.573522",
        "authors": [{
            "type": "Person",
            "orcid": "0000-0002-6935-0047",
            "familyNames": ["Penker"],
            "givenNames": ["Sapir"],
            "affiliations": [{
                "type": "Organization",
                "name": "Department of Medical Neurobiology, Faculty of Medicine and IMRIC, The Hebrew University of Jerusalem",
            }],
        }],
        "content": []
    }))?;
    canonicalize(&mut article).await?;

    if let Node::Article(Article {
        authors: Some(authors),
        ..
    }) = article
    {
        if let Some(Author::Person(Person { affiliations, .. })) = authors.first() {
            assert!(
                affiliations
                    .iter()
                    .flatten()
                    .next()
                    .and_then(|org| org.ror.as_deref())
                    .is_some_and(|ror| ror.starts_with('S'))
            );
        } else {
            bail!("Not a person")
        }
    } else {
        bail!("No authors!")
    };

    Ok(())
}
