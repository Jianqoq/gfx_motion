//! Compiled interpolation of native units, transforms, paths, shadows and resolved colors.
//! CSS variables stay opaque; resolving their environment belongs to the native adapter.
use crate::{
    Error, finite,
    interpolate::{Color, mix_number},
};
mod color;
mod tokens;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Number(f64),
    Color(Color),
    Variable(String),
}
impl Token {
    fn kind(&self) -> usize {
        match self {
            Self::Number(_) => 0,
            Self::Color(_) => 1,
            Self::Variable(_) => 2,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Complex {
    source: String,
    split: Vec<String>,
    tokens: Vec<Token>,
}
impl Complex {
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }
    /// Compile a host-specific typed template without formatting or reparsing every sample.
    /// Literals are lossless; in particular, exponent notation remains literal `e` plus decimal
    /// tokens because that is Motion's complex-value grammar, not an SVG numeric parser.
    pub fn parts(&self) -> impl ExactSizeIterator<Item = (&str, Option<&Token>)> {
        self.split
            .iter()
            .enumerate()
            .map(|(i, literal)| (literal.as_str(), self.tokens.get(i)))
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    fn format(&self, values: &[Token]) -> String {
        let mut output = String::with_capacity(self.source.len());
        for (i, literal) in self.split.iter().enumerate() {
            output.push_str(literal);
            if let Some(token) = values.get(i) {
                match token {
                    Token::Number(value) => output.push_str(&number(*value)),
                    Token::Color(color) => output.push_str(&color.to_rgba()),
                    Token::Variable(text) => output.push_str(text),
                }
            }
        }
        output
    }
    pub fn animatable_none(&self) -> String {
        self.format(
            &self
                .tokens
                .iter()
                .enumerate()
                .map(|(i, token)| match token {
                    Token::Number(_) if !self.split[i].trim_end().ends_with('/') => {
                        Token::Number(0.0)
                    }
                    Token::Color(color) => Token::Color(Color {
                        alpha: 0.0,
                        ..*color
                    }),
                    token => token.clone(),
                })
                .collect::<Vec<_>>(),
        )
    }
}
pub(super) fn number(value: f64) -> String {
    let value = if value.abs() < 1e15 {
        ((value * 100000.0) + 0.5).floor() / 100000.0
    } else {
        value
    };
    if value == 0.0 {
        "0".to_owned()
    } else {
        value.to_string()
    }
}
#[derive(Clone, Debug)]
pub struct ComplexMixer {
    from: Complex,
    to: Complex,
    ordered: Option<Vec<Token>>,
}
impl ComplexMixer {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Result<Self, Error> {
        let (from, to) = (Complex::parse(from)?, Complex::parse(to)?);
        let counts = |value: &Complex| {
            let mut counts = [0; 3];
            for token in &value.tokens {
                counts[token.kind()] += 1;
            }
            counts
        };
        let (a, b) = (counts(&from), counts(&to));
        let ordered = if a[0] >= b[0] && a[1] == b[1] && a[2] == b[2] {
            let mut offsets = [0; 3];
            Some(
                to.tokens
                    .iter()
                    .map(|token| {
                        let kind = token.kind();
                        let value = from
                            .tokens
                            .iter()
                            .filter(|token| token.kind() == kind)
                            .nth(offsets[kind])
                            .expect("compatible token counts")
                            .clone();
                        offsets[kind] += 1;
                        value
                    })
                    .collect(),
            )
        } else {
            None
        };
        Ok(Self { from, to, ordered })
    }
    pub fn sample(&self, progress: f64) -> Result<String, Error> {
        finite(progress)?;
        let invisible = |text: &str| matches!(text, "none" | "hidden");
        if self.from.tokens.is_empty() && self.to.tokens.is_empty() {
            if invisible(&self.from.source) {
                return Ok(if progress <= 0.0 {
                    &self.from.source
                } else {
                    &self.to.source
                }
                .clone());
            }
            if invisible(&self.to.source) {
                return Ok(if progress >= 1.0 {
                    &self.to.source
                } else {
                    &self.from.source
                }
                .clone());
            }
        }
        let Some(ordered) = &self.ordered else {
            return Ok(if progress > 0.0 {
                &self.to.source
            } else {
                &self.from.source
            }
            .clone());
        };
        let values = ordered
            .iter()
            .zip(&self.to.tokens)
            .map(|(from, to)| match (from, to) {
                (Token::Number(a), Token::Number(b)) => {
                    finite(mix_number(*a, *b, progress)).map(Token::Number)
                }
                (Token::Color(a), Token::Color(b)) => a.mix(*b, progress).map(Token::Color),
                (Token::Variable(a), Token::Variable(b)) => {
                    Ok(Token::Variable(if progress > 0.0 { b } else { a }.clone()))
                }
                _ => Err(Error::IncompatibleValues),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.to.format(&values))
    }
}
