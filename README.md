<div align="center">
  <img src="docs/images/stencila.png" alt="Stencila" width="300">
</div>

# Stencila

Stencila helps you create, execute, and publish documents that contain code and data. It brings prose, code, and results together in one document to support reproducible work.

With Stencila you can:

- Execute code in documents using kernels for languages such as Python, R, Bash, and JavaScript.
- Convert documents between formats, including Stencila Markdown, HTML, Jupyter notebooks, and Word.
- Represent documents with the [Stencila Schema](schema).
- Use the command-line interface (CLI), Python and Node.js bindings, and TypeScript types.

## Install

### CLI

On Linux or macOS, install the latest stable release with:

```sh
curl -LsSf https://stencila.io/install.sh | bash
```

To install a specific release, pass its tag to the script:

```sh
curl -LsSf https://stencila.io/install.sh | bash -s -- v3.0.0
```

On Windows, download the Windows archive from [GitHub Releases](https://github.com/stencila/stencila/releases). Extract it and put `stencila.exe` on your `PATH`.

You can also use the Docker image:

```sh
docker pull stencila/stencila
docker run --rm stencila/stencila --help
```

### Libraries

Install the Python package:

```sh
python -m pip install stencila
```

Install the Node.js bindings or TypeScript types:

```sh
npm install @stencila/node
npm install @stencila/types
```

## Use

Create a file named `report.smd` with this content:

````markdown
# Report

```python exec
print("Hello world!")
```
````

Execute the document with:

```sh
stencila execute report.smd
```

This command saves the document after execution. Use `--no-save` to leave the input file unchanged. Execution requires the relevant language runtime and any packages used by the document.

Convert the document to HTML with:

```sh
stencila convert report.smd report.html
```

For command options, run `stencila --help` or `stencila execute --help`. For examples, see the [examples directory](examples).

## Documentation

- [CLI source](rust/cli)
- [Format definitions](rust/format)
- [Schema definitions](schema)
- [Tutorials](docs/tutorials) and [walkthroughs](docs/walkthroughs)

## Develop

The main parts of this repository are:

- [`schema`](schema): YAML definitions for the Stencila Schema.
- [`json`](json): Generated JSON Schema and JSON-LD files.
- [`rust`](rust): Core Rust crates and the CLI.
- [`python`](python): Python types and bindings.
- [`ts`](ts): Generated TypeScript types.
- [`node`](node): Node.js bindings.
- [`web`](web): Web components and frontend code.
- [`docs`](docs) and [`examples`](examples): Documentation and example documents.
- [`scripts`](scripts): Development and release scripts.

To build the CLI from a checkout of `main`, run `bash scripts/install-main.sh`. See the [release guide](docs/RELEASING.md) for release procedures.

Stencila is licensed under Apache-2.0. The repository uses [REUSE](https://reuse.software/) metadata for file-level licenses. Run `make license` to check the metadata.

## 🙏 Acknowledgements

Stencila is built on the shoulders of many open source projects. Our sincere thanks to all the maintainers and contributors of those projects for their vision, enthusiasm and dedication. But most of all for all their hard work! The following open source projects in particular have an important role in the current version of Stencila. We sponsor these projects where, and to an extent, possible through [GitHub Sponsors](https://github.com/orgs/stencila/sponsoring) and [Open Collective](https://opencollective.com/stencila).

|                                                  | Link                                  | Summary                                                                                                                                 |
| ------------------------------------------------ | ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/images/automerge.png" width="80"> | [Automerge](https://automerge.org/)   | A Rust library of data structures for building collaborative applications.                                                              |
| <img src="docs/images/clap.png" width="80">      | [Clap](https://crates.io/crates/clap) | A Command Line Argument Parser for Rust.                                                                                                |
| <img src="docs/images/napi.png" width="80">      | [NAPI-RS](https://napi.rs)            | A framework for building pre-compiled Node.js addons in Rust.                                                                           |
| <img src="docs/images/pyo3.png" width="80">      | [PyO<sub>3</sub>](https://pyo3.rs)    | Rust bindings for Python, including tools for creating native Python extension modules.                                                 |
| <img src="docs/images/rust.png" width="80">      | [Rust](https://www.rust-lang.org/)    | A multi-paradigm, high-level, general-purpose programming language which emphasizes performance, type safety, and concurrency.          |
| <img src="docs/images/ferris.png" width="80">    | [Serde](https://serde.rs/)            | A framework for **ser**ializing and **de**serializing Rust data structures efficiently and generically.                                 |
| <img src="docs/images/similar.png" width="80">   | [Similar](https://insta.rs/similar/)  | A Rust library of diffing algorithms including Patience and Hunt–McIlroy / Hunt–Szymanski LCS.                                          |
| <img src="docs/images/tokio.png" width="80">     | [Tokio](https://tokio.rs/)            | An asynchronous runtime for Rust which provides the building blocks needed for writing network applications without compromising speed. |

## 💖 Supporters

We wouldn’t be doing this without the support of these forward looking organizations.

<div>
  <p align="center"><a href="https://astera.org/"><img src="docs/images/astera.png" height="70"></img></a><p>
  <p align="center"><a href="https://sloan.org/"><img src="docs/images/sloan.png" height="70"></img></a><p>
  <p align="center"><a href="https://elifesciences.org/"><img src="docs/images/elife.svg" height="70"></img></a><p>
  <p align="center"><a href="https://nlnet.nl/"><img src="docs/images/nlnet.svg" height="70"></img></a><p>
  <p align="center"><a href="https://coko.foundation/"><img src="docs/images/coko.png" height="70"></img></a><p>
  <p align="center"><a href="https://www.codeforsociety.org/"><img src="docs/images/css.png" height="70"></img></a><p>
  <p align="center"><a href="https://www.callaghaninnovation.govt.nz/"><img src="docs/images/callaghan.png" height="70"></img></a><p>
  <p align="center"><a href="https://www.mbie.govt.nz"><img src="docs/images/mbie.jpeg" height="70"></img></a><p>
  <p align="center"><a href="https://volcanica/"><img src="docs/images/volcanica.png" height="70"></img></a><p>
</div>

## 🙌 Contributors

Thank you to _all_ our contributors (not just the ones that submitted code!). If you made a contribution but are not listed here please create an issue, or PR, [like this](https://allcontributors.org/docs/en/bot/usage#all-contributors-add).

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://ackerleytng.github.io/blog/"><img src="https://avatars.githubusercontent.com/u/2399902?v=4" width="100px;" alt="Ackerley Tng" title="Ackerley Tng"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/apawlik"><img src="https://avatars2.githubusercontent.com/u/2358535?v=4" width="100px;" alt="Aleksandra Pawlik" title="Aleksandra Pawlik"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://ketch.me"><img src="https://avatars2.githubusercontent.com/u/1646307?v=4" width="100px;" alt="Alex Ketch" title="Alex Ketch"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/beneboy"><img src="https://avatars1.githubusercontent.com/u/292725?v=4" width="100px;" alt="Ben Shaw" title="Ben Shaw"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/colettedoughty"><img src="https://avatars.githubusercontent.com/u/64813273?v=4" width="100px;" alt="Colette Doughty" title="Colette Doughty"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Integral"><img src="https://avatars.githubusercontent.com/u/182010?v=4" width="100px;" alt="Daniel Beilinson" title="Daniel Beilinson"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://uk.linkedin.com/in/daniel-ecer"><img src="https://avatars.githubusercontent.com/u/1016473?v=4" width="100px;" alt="Daniel Ecer" title="Daniel Ecer"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://orcid.org/0000-0001-9488-1870"><img src="https://avatars.githubusercontent.com/u/465923?v=4" width="100px;" alt="Daniel Mietchen" title="Daniel Mietchen"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://nordholmen.net/"><img src="https://avatars.githubusercontent.com/u/1325054?v=4" width="100px;" alt="Daniel Nüst" title="Daniel Nüst"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/daniellecrobinson"><img src="https://avatars.githubusercontent.com/u/13207169?v=4" width="100px;" alt="Danielle Robinson" title="Danielle Robinson"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/discodavey"><img src="https://avatars.githubusercontent.com/u/745794?v=4" width="100px;" alt="Dave" title="Dave"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/davidcmoulton"><img src="https://avatars.githubusercontent.com/u/2893480?v=4" width="100px;" alt="David Moulton" title="David Moulton"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/finlay"><img src="https://avatars.githubusercontent.com/u/777798?v=4" width="100px;" alt="Finlay Thompson" title="Finlay Thompson"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/fkmendes"><img src="https://avatars.githubusercontent.com/u/10715960?v=4" width="100px;" alt="Fábio H. K. Mendes" title="Fábio H. K. Mendes"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/kayakr"><img src="https://avatars.githubusercontent.com/u/208184?v=4" width="100px;" alt="J Hunt" title="J Hunt"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://toki.io"><img src="https://avatars1.githubusercontent.com/u/10161095?v=4" width="100px;" alt="Jacqueline" title="Jacqueline"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/jamestwebber"><img src="https://avatars.githubusercontent.com/u/963647?v=4" width="100px;" alt="James Webber" title="James Webber"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://juretriglav.si/"><img src="https://avatars.githubusercontent.com/u/238667?v=4" width="100px;" alt="Jure Triglav" title="Jure Triglav"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://larsgw.github.io/"><img src="https://avatars.githubusercontent.com/u/14018963?v=4" width="100px;" alt="Lars Willighagen" title="Lars Willighagen"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://has100ideas.com"><img src="https://avatars0.githubusercontent.com/u/57006?v=4" width="100px;" alt="Mac Cowell" title="Mac Cowell"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/elfring"><img src="https://avatars.githubusercontent.com/u/660477?v=4" width="100px;" alt="Markus Elfring" title="Markus Elfring"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/michael"><img src="https://avatars.githubusercontent.com/u/2931?v=4" width="100px;" alt="Michael Aufreiter" title="Michael Aufreiter"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://moranegg.github.io/"><img src="https://avatars.githubusercontent.com/u/6273005?v=4" width="100px;" alt="Morane Gruenpeter" title="Morane Gruenpeter"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/MorphicResonance"><img src="https://avatars.githubusercontent.com/u/55984436?v=4" width="100px;" alt="MorphicResonance" title="MorphicResonance"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Cumol"><img src="https://avatars.githubusercontent.com/u/4943380?v=4" width="100px;" alt="Muad Abd El Hay" title="Muad Abd El Hay"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/nokome"><img src="https://avatars0.githubusercontent.com/u/1152336?v=4" width="100px;" alt="Nokome Bentley" title="Nokome Bentley"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/obuchtala"><img src="https://avatars.githubusercontent.com/u/284099?v=4" width="100px;" alt="Oliver Buchtala" title="Oliver Buchtala"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/rgaiacs"><img src="https://avatars.githubusercontent.com/u/1506457?v=4" width="100px;" alt="Raniere Silva" title="Raniere Silva"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://remi.rampin.org/"><img src="https://avatars.githubusercontent.com/u/426784?v=4" width="100px;" alt="Remi Rampin" title="Remi Rampin"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/richlysakowski"><img src="https://avatars.githubusercontent.com/u/9345711?v=4" width="100px;" alt="Rich Lysakowski" title="Rich Lysakowski"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/rgieseke"><img src="https://avatars.githubusercontent.com/u/198537?v=4" width="100px;" alt="Robert Gieseke" title="Robert Gieseke"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://sethvincent.com/"><img src="https://avatars.githubusercontent.com/u/164214?v=4" width="100px;" alt="Seth Vincent" title="Seth Vincent"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/stefanfritsch"><img src="https://avatars.githubusercontent.com/u/7372706?v=4" width="100px;" alt="Stefan Fritsch" title="Stefan Fritsch"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://sirinath.com/"><img src="https://avatars.githubusercontent.com/u/637415?v=4" width="100px;" alt="Suminda Sirinath Salpitikorala Dharmasena" title="Suminda Sirinath Salpitikorala Dharmasena"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://tim.mcnamara.nz/"><img src="https://avatars.githubusercontent.com/u/27889?v=4" width="100px;" alt="Tim McNamara" title="Tim McNamara"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/wooorm"><img src="https://avatars.githubusercontent.com/u/944406?v=4" width="100px;" alt="Titus" title="Titus"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://blog.ouseful.info/"><img src="https://avatars.githubusercontent.com/u/82988?v=4" width="100px;" alt="Tony Hirst" title="Tony Hirst"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/ouboub"><img src="https://avatars.githubusercontent.com/u/5957203?v=4" width="100px;" alt="Uwe Brauer" title="Uwe Brauer"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://vsoch.github.io"><img src="https://avatars0.githubusercontent.com/u/814322?v=4" width="100px;" alt="Vanessasaurus" title="Vanessasaurus"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://neurathsboat.blog/"><img src="https://avatars.githubusercontent.com/u/1205023?v=4" width="100px;" alt="Vassilis Kehayas" title="Vassilis Kehayas"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/alexandr-sisiuc"><img src="https://avatars.githubusercontent.com/u/80925015?v=4" width="100px;" alt="alexandr-sisiuc" title="alexandr-sisiuc"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/asisiuc"><img src="https://avatars0.githubusercontent.com/u/17000527?v=4" width="100px;" alt="asisiuc" title="asisiuc"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/campbellyamane"><img src="https://avatars.githubusercontent.com/u/26848216?v=4" width="100px;" alt="campbellyamane" title="campbellyamane"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/ern0"><img src="https://avatars.githubusercontent.com/u/1758588?v=4" width="100px;" alt="ern0 - Zalka Ernő" title="ern0 - Zalka Ernő"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/grayflow"><img src="https://avatars.githubusercontent.com/u/70041?v=4" width="100px;" alt="grayflow" title="grayflow"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/happydentist"><img src="https://avatars.githubusercontent.com/u/35398116?v=4" width="100px;" alt="happydentist" title="happydentist"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/huang12zheng"><img src="https://avatars.githubusercontent.com/u/28038074?v=4" width="100px;" alt="huang12zheng" title="huang12zheng"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/ignatiusm"><img src="https://avatars.githubusercontent.com/u/11403879?v=4" width="100px;" alt="ignatiusm" title="ignatiusm"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/jm-observer"><img src="https://avatars.githubusercontent.com/u/50091488?v=4" width="100px;" alt="jmhuang" title="jmhuang"/></a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://jonrichter.de/"><img src="https://avatars.githubusercontent.com/u/1645308?v=4" width="100px;" alt="jon r" title="jon r"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://nyanpasu64.gitlab.io/"><img src="https://avatars.githubusercontent.com/u/913957?v=4" width="100px;" alt="kitten" title="kitten"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/solsson"><img src="https://avatars.githubusercontent.com/u/144945?v=4" width="100px;" alt="solsson" title="solsson"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://www.danbeekim.org/"><img src="https://avatars.githubusercontent.com/u/27739141?v=4" width="100px;" alt="taunsquared" title="taunsquared"/></a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/yasirs"><img src="https://avatars.githubusercontent.com/u/400538?v=4" width="100px;" alt="yasirs" title="yasirs"/></a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->
