# Release Stencila

Start on a clean `main` branch with the release workflows committed. Pass a version without the leading `v` to the bump script. It checks generated files, updates manifests and lockfiles, then pauses for you to edit `CHANGELOG.md` before it commits and tags the release.

For example, to prepare the first 3.0 alpha and review it locally, run

```sh
bash scripts/bump-version.sh 3.0.0-alpha.1
git show
```

When ready to publish, push the branch first so GitHub uses the updated workflows, then push just the release tag.

```sh
git push && git push origin v3.0.0-alpha.1
```

Repeat with `3.0.0-alpha.2`, optionally `3.0.0-alpha.3`, then `3.0.0` for the stable release. Use the corresponding `v`-prefixed tag each time.

The [version workflow](.github/workflows/version.yml) dispatches the following releases. The [Node SDK](.github/workflows/release-npm.yml) has a separate manual workflow.

| Distribution | First alpha | Stable release |
| --- | --- | --- |
| [CLI](.github/workflows/release-cli.yml) | GitHub prerelease `v3.0.0-alpha.1` | Regular release `v3.0.0` |
| Docker | `stencila/stencila:v3.0.0-alpha.1` | `stencila/stencila:v3.0.0` and `latest` |
| [TypeScript types](.github/workflows/release-types.yml) | `@stencila/types@alpha` | `@stencila/types@latest` |
| [Python packages](.github/workflows/release-python.yml) | `stencila==3.0.0a1` and `stencila-types==3.0.0a1` | Both at `3.0.0` |
| [SchemaStore](.github/workflows/release-schemastore.yml) | Skipped | Submit schema updates |

To try a specific CLI alpha on Linux or macOS, run `bash install.sh v3.0.0-alpha.1` from this repository. The default installer and `stencila upgrade` follow stable releases.

