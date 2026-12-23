//! Shader text as a flat list of words, macros already resolved.

use pp_rs::pp::Preprocessor;
use pp_rs::token::{Punct, TokenValue};

pub type Words = Vec<String>;

pub fn split(text: &str) -> Result<Words, String> {
    let mut out = Words::new();
    for token in Preprocessor::new(text) {
        let token = token.map_err(|(e, at)| {
            let from = (at.start as usize).saturating_sub(160);
            format!(
                "{e:?} near:\n{}",
                text.get(from..(at.end as usize + 80).min(text.len()))
                    .unwrap_or_default()
            )
        })?;
        match token.value {
            TokenValue::Ident(name) => out.push(name),
            TokenValue::Integer(i) => out.push(if i.signed {
                i.value.to_string()
            } else {
                format!("{}u", i.value)
            }),
            TokenValue::Float(f) => out.push(format!("{:?}", f.value)),
            TokenValue::Punct(p) => out.push(punct(&p).into()),
            TokenValue::Version(_) | TokenValue::Extension(_) | TokenValue::Pragma(_) => {}
        }
    }
    Ok(out)
}

pub fn join(words: &[String]) -> String {
    let mut out = String::with_capacity(words.len() * 6);
    for w in words {
        out.push_str(w);
        out.push(if matches!(w.as_str(), ";" | "{" | "}") {
            '\n'
        } else {
            ' '
        });
    }
    out
}

fn punct(p: &Punct) -> &'static str {
    match p {
        Punct::AddAssign => "+=",
        Punct::SubAssign => "-=",
        Punct::MulAssign => "*=",
        Punct::DivAssign => "/=",
        Punct::ModAssign => "%=",
        Punct::LeftShiftAssign => "<<=",
        Punct::RightShiftAssign => ">>=",
        Punct::AndAssign => "&=",
        Punct::XorAssign => "^=",
        Punct::OrAssign => "|=",
        Punct::Increment => "++",
        Punct::Decrement => "--",
        Punct::LogicalAnd => "&&",
        Punct::LogicalOr => "||",
        Punct::LogicalXor => "^^",
        Punct::LessEqual => "<=",
        Punct::GreaterEqual => ">=",
        Punct::EqualEqual => "==",
        Punct::NotEqual => "!=",
        Punct::LeftShift => "<<",
        Punct::RightShift => ">>",
        Punct::LeftBrace => "{",
        Punct::RightBrace => "}",
        Punct::LeftParen => "(",
        Punct::RightParen => ")",
        Punct::LeftBracket => "[",
        Punct::RightBracket => "]",
        Punct::LeftAngle => "<",
        Punct::RightAngle => ">",
        Punct::Semicolon => ";",
        Punct::Comma => ",",
        Punct::Colon => ":",
        Punct::Dot => ".",
        Punct::Equal => "=",
        Punct::Bang => "!",
        Punct::Minus => "-",
        Punct::Tilde => "~",
        Punct::Plus => "+",
        Punct::Star => "*",
        Punct::Slash => "/",
        Punct::Percent => "%",
        Punct::Pipe => "|",
        Punct::Caret => "^",
        Punct::Ampersand => "&",
        Punct::Question => "?",
    }
}
