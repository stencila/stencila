---
title: Signing
description: Sign Content Credentials using a local signing identity.
---

Stencila signs new Content Credentials locally. The [provenance profile](profiles)
controls which details the manifest includes. The signing identity determines
which certificate signs it.

## Local Signing

Local signing uses certificate and key material on your machine. Create the
default local identity with:

```sh
stencila credentials init
```

Local signing is useful while developing a workflow or sharing files inside a
small team, but public verifiers should usually report the signer as untrusted
or unrecognized unless your workflow provides custom trust anchors.

## Site Rendering

For workspace-wide render defaults, configure Content Credentials at the root
of `stencila.toml`:

```toml
[content-credentials]
enabled = true
profile = "public"
signer = "local"
```

For sites, you can also enable or override Content Credentials under `site`:

```toml
[site]
content-credentials = true
```

Use the detailed site form to override the root profile or signer:

```toml
[site.content-credentials]
profile = "public"
signer = "local"
```

During site rendering, Stencila signs extracted media assets and annotates the
HTML image components with compact manifest metadata. The signed asset bytes
and their C2PA manifests remain the source of truth for verification.

## Manifest Identity

Stencila records how the manifest was generated and signed in standard C2PA
`claim_generator_info`, using Stencila extension keys for the two facts generic
C2PA fields do not distinguish:

| Scenario | `name` | `org.stencila.generated_by` | `org.stencila.signed_by` |
|----------|--------|-----------------------------|--------------------------|
| Rendered locally, signed locally | `Stencila CLI` | `client` | `local` |
| Rendered locally, signed by Stencila Cloud | `Stencila Cloud Signing Service` | `client` | `stencila-cloud` |
| Rendered and signed by Stencila Cloud | `Stencila Cloud` | `stencila-cloud` | `stencila-cloud` |

The Cloud entries describe historical manifests. They can still be inspected
and verified using the same trust policy as other signed assets.
