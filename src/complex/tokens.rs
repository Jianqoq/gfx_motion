use super::{Complex, Token};
use crate::{Error, finite, interpolate::Color};

// This intentionally matches Motion's decimal token grammar (not exponent notation).
pub(super) fn numeric_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    let integer = i;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    let had_integer = i != integer;
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        return Some(i);
    }
    had_integer.then_some(i)
}
pub(super) fn numbers(text: &str) -> Result<Vec<f64>, Error> {
    let mut result = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if let Some(end) = numeric_end(text, i) {
            result.push(finite(
                text[i..end]
                    .parse()
                    .map_err(|_| Error::IncompatibleValues)?,
            )?);
            i = end;
        } else {
            i += text[i..].chars().next().expect("inside string").len_utf8();
        }
    }
    Ok(result)
}
fn balanced_end(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    for (offset, character) in text[open..].char_indices() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset + 1);
                }
            }
            _ => {}
        }
    }
    None
}
impl Complex {
    pub fn parse(source: impl Into<String>) -> Result<Self, Error> {
        let source = source.into();
        let mut tokens = Vec::new();
        let mut split = Vec::new();
        let (mut i, mut literal) = (0, 0);
        while i < source.len() {
            let remaining = &source[i..];
            let mut parsed = None;
            let variable_open = remaining.strip_prefix("var").and_then(|text| {
                let skipped = text.len() - text.trim_start().len();
                text.trim_start()
                    .starts_with('(')
                    .then_some(i + 3 + skipped)
            });
            if let Some(open) = variable_open
                && source[open + 1..].trim_start().starts_with("--")
                && let Some(end) = balanced_end(&source, open)
            {
                parsed = Some((end, Token::Variable(source[i..end].to_owned())));
            } else if let Some(hex) = remaining.strip_prefix('#') {
                let end = i + 1 + hex.bytes().take_while(u8::is_ascii_hexdigit).count();
                if let Ok(color) = Color::parse(&source[i..end]) {
                    parsed = Some((end, Token::Color(color)));
                }
            } else if ["rgb(", "rgba(", "hsl(", "hsla("].iter().any(|prefix| {
                remaining
                    .get(..prefix.len())
                    .is_some_and(|text| text.eq_ignore_ascii_case(prefix))
            }) {
                let open = i + remaining.find('(').expect("matched color function");
                if let Some(end) = balanced_end(&source, open)
                    && let Ok(color) = Color::parse(&source[i..end])
                {
                    parsed = Some((end, Token::Color(color)));
                }
            }
            if parsed.is_none()
                && let Some(end) = numeric_end(&source, i)
            {
                // Ignore digits in function identifiers, for example matrix3d(...).
                let suffix = &source[end..];
                let name_end = suffix.bytes().take_while(u8::is_ascii_alphabetic).count();
                if suffix.as_bytes().get(name_end) != Some(&b'(') {
                    parsed = Some((
                        end,
                        Token::Number(finite(
                            source[i..end]
                                .parse()
                                .map_err(|_| Error::IncompatibleValues)?,
                        )?),
                    ));
                }
            }
            if let Some((end, token)) = parsed {
                split.push(source[literal..i].to_owned());
                tokens.push(token);
                i = end;
                literal = end;
            } else {
                i += remaining.chars().next().expect("inside string").len_utf8();
            }
        }
        split.push(source[literal..].to_owned());
        Ok(Self {
            source,
            split,
            tokens,
        })
    }
}
