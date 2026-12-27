use strum::Display;

use stencila_codec::{Message, MessageLevel, Messages, stencila_format::Format};

/// Check Markdown prior to decoding
pub fn check(md: &str, _format: &Format) -> Messages {
    let mut messages = Messages::default();

    // Iterate over lines finding those that should have pairs
    // or which use unrecognized directive names
    let mut colon_fences = Vec::new();
    let mut code = super::CodeFence::default();
    let mut opening = 0;
    let mut dollar_fences = Vec::new();
    for (index, line) in md.lines().enumerate() {
        if code.0.is_none() {
            opening = index;
        }
        if code.consume(line) {
            continue;
        }
        let line = line.trim_start();
        let colons = line.bytes().take_while(|&b| b == b':').count();
        let dollars = line.bytes().take_while(|&b| b == b'$').count();
        let trailing_chars = !line[colons..].trim().is_empty();

        // Determine if an opening or closing line
        #[derive(Display)]
        enum Fence {
            No,
            #[strum(to_string = "opening colon fence")]
            OpeningColons(usize),
            #[strum(to_string = "closing colon fence")]
            ClosingColons(usize),
            #[strum(to_string = "separating colon fence")]
            SeparatingColons(usize),
            #[strum(to_string = "dollar fence")]
            Dollars(usize),
        }
        let fence = if colons >= 3 {
            // Is this a self-closing, or separating, colon fence or brackets?
            let (self_closing, separating) = if trailing_chars {
                let line = line.trim_start_matches(':').trim();
                if line.starts_with("appendix")
                    || line.starts_with("include")
                    || line.starts_with("call")
                    || line.starts_with("chat") && !line.starts_with("chat/")
                    || line.starts_with("prompt")
                    || line.ends_with(":::")
                    || line.ends_with(">>>")
                {
                    (true, false)
                } else if line.starts_with("elif") || line.starts_with("else") {
                    (false, true)
                } else {
                    (false, false)
                }
            } else {
                (false, false)
            };

            if self_closing {
                Fence::No
            } else if separating {
                Fence::SeparatingColons(colons)
            } else if trailing_chars {
                Fence::OpeningColons(colons)
            } else {
                Fence::ClosingColons(colons)
            }
        } else if dollars >= 2 {
            Fence::Dollars(dollars)
        } else {
            Fence::No
        };

        match fence {
            Fence::OpeningColons(..) => colon_fences.push((index, fence)),
            Fence::SeparatingColons(separating_colons) => {
                match colon_fences.last() {
                    Some(&(opening_line, Fence::OpeningColons(opening_colons))) => {
                        if separating_colons != opening_colons {
                            messages.push(warning(index,
                                format!(
                                    "Number of separating colons differs from opening colons on line {opening_line} ({separating_colons} != {opening_colons})",
                                    opening_line = opening_line + 1
                            )));
                        }
                        colon_fences.pop();
                    }
                    Some(&(
                        separating_line,
                        Fence::SeparatingColons(previous_separating_colons),
                    )) => {
                        if separating_colons != previous_separating_colons {
                            messages.push(warning(index,
                                format!(
                                    "Number of separating colons differs from opening colons on line {separating_line} ({separating_colons} != {previous_separating_colons})",
                                    separating_line = separating_line + 1
                            )));
                        }
                        colon_fences.pop();
                    }
                    Some(..) => {}
                    None => messages.push(error(index, "Unpaired separating colon fence")),
                }
                colon_fences.push((index, fence));
            }
            Fence::ClosingColons(closing_colons) => match colon_fences.last() {
                Some(&(opening_line, Fence::OpeningColons(opening_colons))) => {
                    if closing_colons != opening_colons {
                        messages.push(warning(index,
                                format!(
                                    "Number of closing colons differs from opening colons on line {opening_line} ({closing_colons} != {opening_colons})",
                                    opening_line = opening_line + 1
                            )));
                    }
                    colon_fences.pop();
                }
                Some(&(separating_line, Fence::SeparatingColons(separating_colons))) => {
                    if closing_colons != separating_colons {
                        messages.push(warning(index,
                                format!(
                                    "Number of closing colons differs from separating colons on line {separating_line} ({closing_colons} != {separating_colons})",
                                    separating_line = separating_line + 1
                            )));
                    }
                    colon_fences.pop();
                }
                Some(..) => {}
                None => messages.push(error(index, "Unpaired closing colon fence")),
            },
            Fence::Dollars(dollars) => {
                match dollar_fences.last() {
                    Some(&(opening_line, Fence::Dollars(opening_dollars))) => {
                        if dollars != opening_dollars {
                            messages.push(warning(index,
                                format!(
                                    "Number of closing dollars differs from opening dollars on line {opening_line} ({dollars} != {opening_dollars})",
                                    opening_line = opening_line + 1
                            )));
                        }
                        // Pop off the last opening fence
                        dollar_fences.pop();
                    }
                    Some(..) => {}
                    None => dollar_fences.push((index, Fence::Dollars(dollars))),
                }
            }
            Fence::No => {}
        }
    }

    for (line, fence) in colon_fences {
        messages.push(error(line, format!("Unpaired {fence}")))
    }

    if let Some((marker, _)) = code.0 {
        let kind = if marker == '`' { "backtick" } else { "tilde" };
        messages.push(error(opening, format!("Unpaired opening {kind} fence")));
    }

    for (line, ..) in dollar_fences {
        messages.push(error(line, "Unpaired opening dollar fence"))
    }

    messages
}

fn warning<S: AsRef<str>>(start_line: usize, message: S) -> Message {
    Message {
        level: MessageLevel::Warning,
        message: message.as_ref().into(),
        start_line: Some(start_line),
        ..Default::default()
    }
}

fn error<S: AsRef<str>>(start_line: usize, message: S) -> Message {
    Message {
        level: MessageLevel::Error,
        message: message.as_ref().into(),
        start_line: Some(start_line),
        ..Default::default()
    }
}
