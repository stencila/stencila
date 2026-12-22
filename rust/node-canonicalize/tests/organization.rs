use eyre::{Result, bail};

use pretty_assertions::assert_eq;
use stencila_node_canonicalize::canonicalize;
use stencila_schema::{Node, Organization};

/// Organization with no name will always fallback to having
/// its ROR derived from CBOR hash
#[tokio::test]
async fn cbor_hash() -> Result<()> {
    let mut org = Node::Organization(Organization {
        ..Default::default()
    });
    canonicalize(&mut org).await?;

    if let Node::Organization(Organization { ror: Some(ror), .. }) = org {
        assert_eq!(ror, "Sddx6tq37")
    } else {
        bail!("No ROR")
    };

    Ok(())
}
