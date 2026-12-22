use eyre::{Result, bail};
use serde_json::json;

use stencila_node_canonicalize::canonicalize;
use stencila_schema::{Author, Node, Person, Reference};

/// Reference with no title will always fallback to having
/// its DOI derived from CBOR hash
#[tokio::test]
async fn cbor_hash() -> Result<()> {
    let mut reference = Node::Reference(Reference {
        ..Default::default()
    });
    canonicalize(&mut reference).await?;

    if let Node::Reference(Reference { doi: Some(doi), .. }) = reference {
        assert!(doi.starts_with("10.0000/stencila."))
    } else {
        bail!("No DOI")
    };

    Ok(())
}

/// Reference with authors having affiliations should have RORs canonicalized
/// even if they have an ORCID
#[tokio::test]
async fn canonicalizes_affiliations_locally() -> Result<()> {
    let mut reference = serde_json::from_value(json!({
        "type": "Reference",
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
        }]
    }))?;
    canonicalize(&mut reference).await?;

    if let Node::Reference(Reference {
        authors: Some(authors),
        ..
    }) = reference
    {
        if let Some(Author::Person(Person {
            orcid,
            affiliations,
            ..
        })) = authors.first()
        {
            assert_eq!(orcid.as_deref(), Some("0000-0002-6935-0047"));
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
