use std::{collections::{HashMap, VecDeque}, sync::Arc};

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    // TODO: maybe something smaller than a whole ass 64bits
    pub text: Arc<str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    LiteralInteger,
    LiteralString,
    Ident,
    Fun,
    Plus,
    Hyphen,
    Star,
    Slash,
    Backslash,
    Semicolon,
    ParenLeft,
    ParenRight,
    BraceLeft,
    BraceRight,
    BracketLeft,
    BracketRight,
    //
    Trivia,
}

fn tokenize(mut input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();

    let mut interner = Vec::<Arc<str>>::new();
    let mut intern = |text: &str| {
        match interner.binary_search_by(|t| (**t).cmp(text)) {
            Ok(pos) => interner[pos].clone(),
            Err(pos) => {
                let arced = Arc::from(text.to_string());
                interner.insert_mut(pos, arced).clone()
            }
        }
    };

    while !input.is_empty() {
        let (kind, len) = match input.chars().next().unwrap() {
            i if i.is_numeric() => {
                let len = input.chars().take_while(|c| c.is_numeric()).count();
                (TokenKind::LiteralInteger, len)
            }
            '"' => {
                let len = input[1..].chars().take_while(|c| *c != '"').count() + 2;
                assert!(
                    input.chars().nth(len - 1) == Some('"'),
                    "Encountered unterminated string literal"
                );
                (TokenKind::LiteralString, len)
            }
            a @ '_' | a if a.is_alphabetic() => {
                let len = input
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .count();
                let kind = match &input[..len] {
                    "fun" => TokenKind::Fun,
                    _ => TokenKind::Ident,
                };
                (kind, len)
            }
            '+' => (TokenKind::Plus, 1),
            '-' => (TokenKind::Hyphen, 1),
            '*' => (TokenKind::Star, 1),
            '/' if input.chars().nth(1) == Some('/') => {
                let len = input.chars().take_while(|c| *c == '\n').count();
                (TokenKind::Trivia, len)
            }
            '/' => (TokenKind::Slash, 1),
            '\\' => (TokenKind::Backslash, 1),
            ';' => (TokenKind::Semicolon, 1),
            '(' => (TokenKind::ParenLeft, 1),
            ')' => (TokenKind::ParenRight, 1),
            '{' => (TokenKind::BraceLeft, 1),
            '}' => (TokenKind::BraceRight, 1),
            '[' => (TokenKind::BracketLeft, 1),
            ']' => (TokenKind::BracketRight, 1),
            w if w.is_whitespace() => {
                let len = input.chars().take_while(|c| c.is_whitespace()).count();
                (TokenKind::Trivia, len)
            }
            _ => todo!(),
        };

        tokens.push(Token { kind, text: intern(&input[..len]) });
        input = &input[len..];
    }

    tokens
}

#[derive(Debug)]
pub struct Tokenizer {
    remaining_tokens: VecDeque<Token>,
}

impl Tokenizer {
    pub fn tokenize(input: &str) -> Self {
        Self {
            remaining_tokens: tokenize(input).into(),
        }
    }

    pub fn peek(&self, n: usize) -> Option<Token> {
        self.remaining_tokens.get(n).cloned()
    }

    pub fn expect(&mut self, kind: TokenKind) -> bool {
        if self.peek(0).is_some_and(|t| t.kind == kind) {
            self.next();
            true
        } else {
            false
        }
    }
}

impl Iterator for Tokenizer {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining_tokens.pop_front()
    }
}
