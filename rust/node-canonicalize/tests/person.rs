use eyre::{Result, bail};

use pretty_assertions::assert_eq;
use stencila_node_canonicalize::canonicalize;
use stencila_schema::{Node, Person};

/// Person with no name will always fallback to having their
/// ORCID derived from CBOR hash
#[tokio::test]
async fn cbor_hash() -> Result<()> {
    let mut person = Node::Person(Person {
        ..Default::default()
    });
    canonicalize(&mut person).await?;

    if let Node::Person(Person {
        orcid: Some(orcid), ..
    }) = person
    {
        assert_eq!(orcid, "S327-4486-9489-6164")
    } else {
        bail!("No ORCID")
    };

    Ok(())
}

#[tokio::test]
async fn preserves_existing_orcids() -> Result<()> {
    for id in ["0000-0002-1825-0097", "O000-0050-8313-8872"] {
        let mut person = Node::Person(Person {
            orcid: Some(id.into()),
            ..Default::default()
        });
        canonicalize(&mut person).await?;
        assert!(matches!(person, Node::Person(Person { orcid: Some(orcid), .. }) if orcid == id));
    }
    Ok(())
}
