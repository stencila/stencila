# Publisher compatibility

These articles exercise the JATS dialects used in [Encoda’s JATS tests](https://github.com/stencila/encoda/tree/38f03f12fc32b72c735ada37ec24c31636e03da1/src/codecs/jats). Run the offline tests from the repository root with `cargo test -p stencila-codec-jats --test examples publishers`.

| Fixture | Source | Features |
| --- | --- | --- |
| biorxiv-532331 | [Cacioppo et al.](https://doi.org/10.1101/2023.03.13.532331) | MECA article XML, preprint version and author notes |
| elife-30274-v1 | [Lewis et al.](https://doi.org/10.7554/eLife.30274) | Collaboration members, grouped figures, supplements and peer review |
| f1000-7-1655-v1 | [Beck et al.](https://doi.org/10.12688/f1000research.16460.1) | Publication status, CRediT roles and ORCIDs in URI elements |
| ijm-00202 | [Bucheli et al.](https://doi.org/10.34196/ijm.00202) | Table cells, footnotes and page ranges |
| medrxiv | Synthetic example modelled on the [medRxiv MECA article](https://doi.org/10.1101/2022.05.30.22275761) | Multi-page image tables and a supplement linked through media |
| plosone-0093988 | [Iyer et al.](https://doi.org/10.1371/journal.pone.0093988) | NLM Publishing 3.0, inline and display formulas |
| plosone-0178565 | [Tiruveedula et al.](https://doi.org/10.1371/journal.pone.0178565) | PubMed identifiers in object-id elements and supporting information |

The six published XML files retain their authorship and [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) notices. They come from `<fixture>/main.jats.xml` in Encoda, except for bioRxiv, which comes from `87253/content/87253.xml`. Only XML is needed. The tests do not fetch DTDs or media.

## Full Encoda comparison

With a local checkout of Encoda at `38f03f12fc32b72c735ada37ec24c31636e03da1`, run the following from the Stencila repository root. Adjust the path for a different checkout location.

```sh
ENCODA_JATS_FIXTURES="$PWD/../encoda/src/codecs/jats/__fixtures__" \
  cargo test -p stencila-codec-jats --test examples encoda -- --ignored
```

The test compares the 12 journal articles and nine XML documents from MECA packages with their re-encoded JATS. It checks titles, body text, structure counts, metadata, bibliographic fields, and cross-reference targets. It also checks that pretty printing and another round trip do not change the recovered structures. The smaller standalone examples exercise decoding and re-encoding separately.

The comparison uses the original XML because the Rust and Encoda schema versions differ. It permits changes such as turning caption titles into bold text, splitting paragraphs around figures, and selecting one representation of a formula. It does not validate against a publisher DTD or test unpacking MECA archives.
