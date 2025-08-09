#![no_std]

extern crate alloc;
use alloc::vec::Vec;
use core::str;

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    CurlyOpen,
    CurlyClose,
    SquareOpen,
    SquareClose,
    Colon,
    Comma,
    String(&'a str),
    Number(&'a str),
    Bool(bool),
    Null,
    Error(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start_utf8: usize,
    pub end_utf8: usize,
    pub start_utf16: usize,
    pub end_utf16: usize,
}

#[derive(Debug, PartialEq)]
pub struct TokenWithSpan<'a> {
    pub token: Token<'a>,
    pub span: Span,
}

pub fn tokenize(input: &str) -> Vec<TokenWithSpan> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut utf16_offset = 0;

    unsafe {
        while i < len {
            let b = *bytes.get_unchecked(i);
            match b {
                b'{' => {
                    tokens.push(simple(
                        Token::CurlyOpen,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b'}' => {
                    tokens.push(simple(
                        Token::CurlyClose,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b'[' => {
                    tokens.push(simple(
                        Token::SquareOpen,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b']' => {
                    tokens.push(simple(
                        Token::SquareClose,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b':' => {
                    tokens.push(simple(
                        Token::Colon,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b',' => {
                    tokens.push(simple(
                        Token::Comma,
                        i,
                        i + 1,
                        utf16_offset,
                        utf16_offset + 1,
                    ));
                    i += 1;
                    utf16_offset += 1;
                }
                b' ' | b'\n' | b'\r' | b'\t' => {
                    let ch = *bytes.get_unchecked(i) as char;
                    utf16_offset += ch.len_utf16();
                    i += 1;
                }
                b'"' => {
                    let start = i + 1;
                    i = start;
                    while i < len && *bytes.get_unchecked(i) != b'"' {
                        i += 1;
                    }
                    let s = str::from_utf8(&bytes[start..i]);
                    let end = i + 1;
                    let slice = &input[start..i.min(len)];
                    let span = Span {
                        start_utf8: start - 1,
                        end_utf8: end,
                        start_utf16: utf16_offset,
                        end_utf16: utf16_offset + count_utf16_units(slice) + 2,
                    };
                    match s {
                        Ok(text) => tokens.push(TokenWithSpan {
                            token: Token::String(text),
                            span,
                        }),
                        Err(_) => tokens.push(TokenWithSpan {
                            token: Token::Error(slice),
                            span,
                        }),
                    }
                    i = end;
                    utf16_offset = span.end_utf16;
                }
                b'-' | b'0'..=b'9' => {
                    let start = i;
                    while i < len
                        && matches!(
                            *bytes.get_unchecked(i),
                            b'-' | b'0'..=b'9' | b'.' | b'e' | b'E' | b'+'
                        )
                    {
                        i += 1;
                    }
                    let s = str::from_utf8(&bytes[start..i]);
                    let slice = &input[start..i.min(len)];
                    let span = Span {
                        start_utf8: start,
                        end_utf8: i,
                        start_utf16: utf16_offset,
                        end_utf16: utf16_offset + count_utf16_units(slice),
                    };
                    match s {
                        Ok(text) => tokens.push(TokenWithSpan {
                            token: Token::Number(text),
                            span,
                        }),
                        Err(_) => tokens.push(TokenWithSpan {
                            token: Token::Error(slice),
                            span,
                        }),
                    }
                    utf16_offset = span.end_utf16;
                }
                b't' if i + 4 <= len && &bytes[i..i + 4] == b"true" => {
                    tokens.push(simple(
                        Token::Bool(true),
                        i,
                        i + 4,
                        utf16_offset,
                        utf16_offset + 4,
                    ));
                    i += 4;
                    utf16_offset += 4;
                }
                b'f' if i + 5 <= len && &bytes[i..i + 5] == b"false" => {
                    tokens.push(simple(
                        Token::Bool(false),
                        i,
                        i + 5,
                        utf16_offset,
                        utf16_offset + 5,
                    ));
                    i += 5;
                    utf16_offset += 5;
                }
                b'n' if i + 4 <= len && &bytes[i..i + 4] == b"null" => {
                    tokens.push(simple(
                        Token::Null,
                        i,
                        i + 4,
                        utf16_offset,
                        utf16_offset + 4,
                    ));
                    i += 4;
                    utf16_offset += 4;
                }
                _ => {
                    let ch = *bytes.get_unchecked(i) as char;
                    tokens.push(TokenWithSpan {
                        token: Token::Error(str::from_utf8_unchecked(&bytes[i..=i])),
                        span: Span {
                            start_utf8: i,
                            end_utf8: i + 1,
                            start_utf16: utf16_offset,
                            end_utf16: utf16_offset + ch.len_utf16(),
                        },
                    });
                    i += 1;
                    utf16_offset += ch.len_utf16();
                }
            }
        }
    }

    tokens
}

fn count_utf16_units(s: &str) -> usize {
    s.chars().map(|c| c.len_utf16()).sum()
}

fn simple<'a>(
    tok: Token<'a>,
    start: usize,
    end: usize,
    utf16_start: usize,
    utf16_end: usize,
) -> TokenWithSpan<'a> {
    TokenWithSpan {
        token: tok,
        span: Span {
            start_utf8: start,
            end_utf8: end,
            start_utf16: utf16_start,
            end_utf16: utf16_end,
        },
    }
}

#[derive(Debug, PartialEq)]
pub enum JsonValue<'a> {
    Object(Vec<(&'a str, JsonValue<'a>)>),
    Array(Vec<JsonValue<'a>>),
    String(&'a str),
    Number(&'a str),
    Bool(bool),
    Null,
    Error(&'a str),
}

pub fn parse<'a>(tokens: &'a [TokenWithSpan<'a>]) -> JsonValue<'a> {
    fn parse_value<'a>(tokens: &mut core::slice::Iter<'_, TokenWithSpan<'a>>) -> JsonValue<'a> {
        match tokens.next() {
            Some(TokenWithSpan {
                token: Token::CurlyOpen,
                ..
            }) => parse_object(tokens),
            Some(TokenWithSpan {
                token: Token::SquareOpen,
                ..
            }) => parse_array(tokens),
            Some(TokenWithSpan {
                token: Token::String(s),
                ..
            }) => JsonValue::String(s),
            Some(TokenWithSpan {
                token: Token::Number(n),
                ..
            }) => JsonValue::Number(n),
            Some(TokenWithSpan {
                token: Token::Bool(b),
                ..
            }) => JsonValue::Bool(*b),
            Some(TokenWithSpan {
                token: Token::Null, ..
            }) => JsonValue::Null,
            Some(TokenWithSpan {
                token: Token::Error(e),
                ..
            }) => JsonValue::Error(e),
            _ => JsonValue::Error("unexpected token"),
        }
    }

    fn parse_array<'a>(tokens: &mut core::slice::Iter<'_, TokenWithSpan<'a>>) -> JsonValue<'a> {
        let mut elements = Vec::new();
        loop {
            match tokens.clone().next() {
                Some(TokenWithSpan {
                    token: Token::SquareClose,
                    ..
                }) => {
                    tokens.next();
                    break;
                }
                Some(_) => {
                    let val = parse_value(tokens);
                    elements.push(val);
                    match tokens.clone().next() {
                        Some(TokenWithSpan {
                            token: Token::Comma,
                            ..
                        }) => {
                            tokens.next();
                        }
                        Some(TokenWithSpan {
                            token: Token::SquareClose,
                            ..
                        }) => {
                            tokens.next();
                            break;
                        }
                        _ => return JsonValue::Error("expected comma or closing bracket"),
                    }
                }
                None => return JsonValue::Error("unexpected end of array"),
            }
        }
        JsonValue::Array(elements)
    }

    fn parse_object<'a>(tokens: &mut core::slice::Iter<'_, TokenWithSpan<'a>>) -> JsonValue<'a> {
        let mut members = Vec::new();
        loop {
            match tokens.clone().next() {
                Some(TokenWithSpan {
                    token: Token::CurlyClose,
                    ..
                }) => {
                    tokens.next();
                    break;
                }
                Some(TokenWithSpan {
                    token: Token::String(key),
                    ..
                }) => {
                    tokens.next();
                    match tokens.next() {
                        Some(TokenWithSpan {
                            token: Token::Colon,
                            ..
                        }) => {
                            let value = parse_value(tokens);
                            members.push((*key, value));
                            match tokens.clone().next() {
                                Some(TokenWithSpan {
                                    token: Token::Comma,
                                    ..
                                }) => {
                                    tokens.next();
                                }
                                Some(TokenWithSpan {
                                    token: Token::CurlyClose,
                                    ..
                                }) => {
                                    tokens.next();
                                    break;
                                }
                                _ => return JsonValue::Error("expected comma or closing brace"),
                            }
                        }
                        _ => return JsonValue::Error("expected colon after key"),
                    }
                }
                _ => return JsonValue::Error("expected key or closing brace"),
            }
        }
        JsonValue::Object(members)
    }

    let mut iter = tokens.iter();
    parse_value(&mut iter)
}

extern crate std;
use std::println;
use std::time::Instant;

fn main() {
    let input = r#"{
        "name": "ChatGPT",
        "version": 4.0,
        "features": ["natural language", "code generation", "reasoning", "math", "json"],
        "isAwesome": true,
        "nullField": null,
        "nested": {
            "a": 1,
            "b": [1, 2, 3, 4, 5, {"deep": "value"}]
        }
    }"#;

    let start = Instant::now();
    let tokens = tokenize(input);
    let token_duration = start.elapsed();

    let start = Instant::now();
    let parsed = parse(&tokens);
    let parse_duration = start.elapsed();

    println!("Token count: {}", tokens.len());
    println!("Tokenization took: {token_duration:?}");
    println!("Parsing took: {parse_duration:?}");
    println!("Parsed JSON: {parsed:#?}");
}
