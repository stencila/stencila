//! Scan the subset of LaTeX that the codec understands. Keep byte offsets
//! into the original source so all unrecognised text passes through verbatim.

#[derive(Clone, Copy)]
pub(super) struct Scanner<'a> {
    source: &'a str,
    pub pos: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn take(&mut self, prefix: &str) -> bool {
        if self.rest().starts_with(prefix) {
            self.pos += prefix.len();
            true
        } else {
            false
        }
    }

    fn spaces(&mut self) {
        self.pos = self.source.len() - self.rest().trim_start().len();
    }

    /// Read a complete control word or a single escaped character.
    fn control(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        let len = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
        let len = if len == 0 {
            rest.chars().next()?.len_utf8()
        } else {
            len
        };
        self.pos += len;
        Some(&rest[..len])
    }

    pub fn arg(&mut self) -> Option<&'a str> {
        self.group('{', '}')
    }

    pub fn option(&mut self) -> Option<&'a str> {
        self.group('[', ']')
    }

    fn group(&mut self, open: char, close: char) -> Option<&'a str> {
        let rest = self.rest().trim_start().strip_prefix(open)?;
        let mut braces = 0;
        let mut escaped = false;
        for (i, ch) in rest.char_indices() {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == close && braces == 0 {
                self.pos = self.source.len() - rest.len() + i + 1;
                return Some(&rest[..i]);
            } else if ch == '{' {
                braces += 1;
            } else if ch == '}' && braces > 0 {
                braces -= 1;
            }
        }
        None
    }

    /// Skip literal text, line comments and verbatim commands.
    pub fn next(&mut self) -> Option<(usize, &'a str)> {
        loop {
            self.pos += self.rest().find(['\\', '%'])?;
            if self.take("%") {
                self.pos += self.rest().find('\n')?;
                continue;
            }
            let start = self.pos;
            self.pos += 1;
            let name = self.control()?;
            if matches!(name, "verb" | "lstinline") {
                self.take("*");
                if name == "lstinline" {
                    self.option();
                }
                let delim = self.rest().chars().next()?;
                self.pos += delim.len_utf8();
                self.pos += self.rest().find([delim, '\n']).unwrap_or(self.rest().len());
                self.take(delim.encode_utf8(&mut [0; 4]));
                continue;
            }
            if name == "begin" {
                let mut check = *self;
                if let Some(
                    env @ ("verbatim" | "verbatim*" | "Verbatim" | "lstlisting" | "minted"
                    | "comment"),
                ) = check.arg()
                {
                    check.literal_body(env)?;
                    *self = check;
                    continue;
                }
            }
            return Some((start, name));
        }
    }

    fn literal_body(&mut self, name: &str) -> Option<&'a str> {
        let end = format!(r"\end{{{name}}}");
        let rest = self.rest();
        let len = rest.find(&end)?;
        self.pos += len + end.len();
        Some(&rest[..len])
    }

    pub fn body(&mut self, env: &str) -> Option<&'a str> {
        if env == "chunk" {
            return self.literal_body(env);
        }
        let begin = self.pos;
        let mut depth = 1;
        while let Some((start, command)) = self.next() {
            if !matches!(command, "begin" | "end") {
                continue;
            }
            let Some(name) = self.arg() else { continue };
            if command == "begin" && name == "chunk" {
                self.literal_body(name)?;
            } else if name == env {
                if command == "begin" {
                    depth += 1;
                } else {
                    depth -= 1;
                    if depth == 0 {
                        return Some(&self.source[begin..start]);
                    }
                }
            }
        }
        None
    }

    fn parse(&mut self, name: &'a str) -> Option<Item<'a>> {
        use Item::*;
        Some(match name {
            "expr" => Expr(self.arg()?),
            "ref" | "autoref" => Ref(name, self.arg()?),
            "cite" | "citep" | "citet" | "citeauthor" | "citeyear" | "citealt" | "citealp"
            | "parencite" | "textcite" => Cite(name, self.option(), self.option(), self.arg()?),
            "input" => Input(self.arg()?),
            "appendix" => {
                self.spaces();
                Appendix
            }
            "printbibliography" => {
                self.option();
                PrintBibliography
            }
            "bibliography" | "bibliographystyle" => {
                self.arg()?;
                Bibtex
            }
            "label" | "section" | "subsection" | "subsubsection" => {
                let (label, command) = if name == "label" {
                    let id = self.arg()?;
                    self.spaces();
                    if !self.take("\\") {
                        return None;
                    }
                    (Some(id), self.control()?)
                } else {
                    (None, name)
                };
                let level = match command {
                    "section" => 1,
                    "subsection" => 2,
                    "subsubsection" => 3,
                    _ => return None,
                };
                let title = self.arg()?;
                self.spaces();
                let label = if label.is_none() && self.take(r"\label") {
                    let id = self.arg()?;
                    self.spaces();
                    Some(id)
                } else {
                    label
                };
                Heading(level, title, label)
            }
            "begin" => {
                let env = self.arg()?;
                match env {
                    "chunk" => Chunk(self.option(), self.body(env)?.trim_start()),
                    "island" => Island(self.option(), self.body(env)?.trim_start()),
                    "for" => For(self.arg()?, self.arg()?, self.body(env)?.trim_start()),
                    "if" => If(self.arg()?, self.body(env)?.trim_start()),
                    _ if matches!(
                        env.strip_suffix('*').unwrap_or(env),
                        "equation" | "align" | "gather" | "multline"
                    ) =>
                    {
                        Math(env, self.body(env)?)
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

pub(super) enum Item<'a> {
    Expr(&'a str),
    Ref(&'a str, &'a str),
    Cite(&'a str, Option<&'a str>, Option<&'a str>, &'a str),
    Input(&'a str),
    Appendix,
    Heading(i64, &'a str, Option<&'a str>),
    Math(&'a str, &'a str),
    Chunk(Option<&'a str>, &'a str),
    For(&'a str, &'a str, &'a str),
    If(&'a str, &'a str),
    Island(Option<&'a str>, &'a str),
    PrintBibliography,
    Bibtex,
}

pub(super) fn items(source: &str) -> impl Iterator<Item = (usize, usize, Item<'_>)> {
    let mut scanner = Scanner::new(source);
    std::iter::from_fn(move || {
        while let Some((start, name)) = scanner.next() {
            let mut trial = scanner;
            if let Some(item) = trial.parse(name) {
                if !matches!(
                    item,
                    Item::Expr(_) | Item::Ref(..) | Item::Cite(..) | Item::Heading(..)
                ) && !trial.take("\r\n")
                {
                    trial.take("\n");
                }
                scanner = trial;
                return Some((start, scanner.pos, item));
            }
        }
        None
    })
}
