//! Parsers for SNBT strings.

use std::borrow::Cow;

use nbt2_java_string::{JavaCodePoint, JavaStr, SmallJavaStr, SmallJavaString};
use winnow::{
    LocatingSlice, Result,
    combinator::{delimited, dispatch, fail, peek, repeat, trace},
    error::{
        ContextError, ParserError,
        StrContext::{self},
        StrContextValue,
    },
    prelude::*,
    token::{any, one_of, take_while},
};

use crate::snbt::SnbtDecodeOptions;

/// Parses an SNBT string
///
/// # Examples
///
/// ```
/// # use ::std::borrow::Cow;
/// # use ::nbt2::snbt::parsers::string_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = string_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse(&mut "\"double quoted\""), Ok(Cow::Borrowed("double quoted".into())));
/// assert_eq!(parser.parse(&mut "'single quoted'"), Ok(Cow::Borrowed("single quoted".into())));
/// assert_eq!(parser.parse(&mut "unquoted"), Ok(Cow::Borrowed("unquoted".into())));
///
/// assert!(parser.parse(&mut "\"mismatched quotes'").is_err());
/// assert!(parser.parse(&mut "-invalid").is_err());
/// ```
#[must_use]
pub fn string_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Cow<'s, SmallJavaStr>, ContextError> {
    trace(
        "string",
        dispatch!(peek(any);
            '"' => quoted_string_parser(options),
            '\'' if options.single_quotes => quoted_string_parser(options),
            _ => unquoted_string_parser(options).map(|s| match s {
                Cow::Borrowed(s) => Cow::Borrowed(JavaStr::from_str(s).into()),
                Cow::Owned(s) => Cow::Owned(SmallJavaString::from(s)),
            }),
        ),
    )
}

/// Parses an SNBT quoted string with escapes
///
/// # Examples
///
/// ```
/// # use ::std::borrow::Cow;
/// # use ::nbt2::snbt::parsers::quoted_string_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = quoted_string_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse(&mut "\"double quoted\""), Ok(Cow::Borrowed("double quoted".into())));
/// assert_eq!(parser.parse(&mut "'single quoted'"), Ok(Cow::Borrowed("single quoted".into())));
/// assert_eq!(parser.parse(&mut "'new\nline'"), Ok(Cow::Borrowed("new\nline".into())));
/// assert_eq!(parser.parse(&mut "\"\""), Ok(Cow::Borrowed("".into())));
/// assert_eq!(parser.parse(&mut "\"\0\""), Ok(Cow::Borrowed("\0".into())));
///
/// assert!(parser.parse(&mut "\"mismatched quotes'").is_err());
/// assert!(parser.parse(&mut "unquoted").is_err());
/// ```
#[must_use]
pub fn quoted_string_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Cow<'s, SmallJavaStr>, ContextError> {
    trace("quoted string", move |input: &mut &'s str| {
        let quote = one_of(('"', '\''))
            .context(StrContext::Expected(StrContextValue::Description(
                "quote character",
            )))
            .parse_next(input)? as u8;

        let initial = *input;
        let mut s = SmallJavaString::new();
        loop {
            let Some(end) = memchr::memchr2(b'\\', quote, input.as_bytes()) else {
                return fail.parse_next(input);
            };

            let found = input.as_bytes()[end];
            let sub = &input[..end];
            *input = &input[end + 1..];

            if found == b'\\' {
                let prev = &initial[..initial.len() - input.len() - 1];
                let escaped = escape_sequence_parser(options).parse_next(input)?;

                if s.is_empty() {
                    s.push_str(prev);
                }

                s.push_str(sub);
                s.push_java(escaped);
            } else if found == quote {
                return Ok(match s.is_empty() {
                    true => Cow::Borrowed(
                        JavaStr::from_str(&initial[..initial.len() - input.len() - 1]).into(),
                    ),
                    false => s.into(),
                });
            }
        }
    })
}

/// Parses an SNBT unquoted string
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::unquoted_string_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = unquoted_string_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse(&mut "simple"), Ok("simple".into()));
///
/// assert!(parser.parse(&mut "-invalid").is_err());
/// ```
#[must_use]
pub fn unquoted_string_parser<'s>(
    _options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Cow<'s, str>, ContextError> {
    trace("unquoted string", move |input: &mut &'s str| {
        let bytes = &mut (*input).as_bytes();
        let span = take_while(1.., char_may_be_unquoted)
            .verify(|s: &[u8]| char_may_start_unquoted(s[0]))
            .span()
            .parse_next(&mut LocatingSlice::new(*bytes))?;

        let len = span.len();
        let res = Cow::Borrowed(&input[span]);
        *input = &input[len..];

        Ok(res)
    })
}

fn escape_sequence_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, JavaCodePoint, ContextError> {
    trace("escape sequence", move |input: &mut &'s str| {
        if !options.escape_sequences {
            fail.parse_next(input)?;
        }

        let extended = options.extended_escape_sequences;

        match input.next_token().ok_or_else(|| {
            let mut e = ContextError::new();
            e.push(StrContext::Expected("escape sequence".into()));
            e
        })? {
            '\\' => Ok(JavaCodePoint::from_char('\\')),
            '\'' => Ok(JavaCodePoint::from_char('\'')),
            '"' => Ok(JavaCodePoint::from_char('"')),
            'b' if extended => Ok(JavaCodePoint::from_char('\x08')),
            'f' if extended => Ok(JavaCodePoint::from_char('\x0C')),
            'n' if extended => Ok(JavaCodePoint::from_char('\n')),
            'r' if extended => Ok(JavaCodePoint::from_char('\r')),
            's' if extended => Ok(JavaCodePoint::from_char(' ')),
            't' if extended => Ok(JavaCodePoint::from_char('\t')),
            'x' if extended => hex_as_char::<2>
                .context(StrContext::Expected("exactly 2 hexadecimal digits".into()))
                .parse_next(input),
            'u' if extended => hex_as_char::<4>
                .context(StrContext::Expected("exactly 4 hexadecimal digits".into()))
                .parse_next(input),
            'U' if extended => hex_as_char::<8>
                .context(StrContext::Expected("exactly 8 hexadecimal digits".into()))
                .parse_next(input),
            'N' if extended => {
                delimited('{', parse_unicode_name.map(JavaCodePoint::from_char), '}')
                    .parse_next(input)
            }
            _ => Err(ParserError::from_input(input)),
        }
    })
}

#[inline]
fn hex_as_char<const LEN: usize>(input: &mut &str) -> winnow::Result<JavaCodePoint> {
    assert!(LEN <= 8);

    repeat(LEN, any.verify(char::is_ascii_hexdigit))
        .fold(|| 0u32, |acc, x: char| (acc << 4) + x.to_digit(16).unwrap())
        .verify_map(JavaCodePoint::from_u32)
        .parse_next(input)
}

#[inline]
fn parse_unicode_name(input: &mut &str) -> Result<char> {
    take_while(1.., ('a'..='z', 'A'..='Z', '0'..='9', '-', '_', ' '))
        .verify_map(unicode_names2::character)
        .parse_next(input)
}

#[inline]
pub(crate) fn char_may_be_unquoted(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'+' || c == b'.' || c == b'_'
}

#[inline]
pub(crate) fn char_may_start_unquoted(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

#[cfg(test)]
mod tests {
    use nbt2_java_string::JavaCodePoint;
    use winnow::Parser;

    use crate::snbt::{SnbtDecodeOptions, parsers::strings::escape_sequence_parser};

    #[test]
    fn test_escapes() {
        let mut parser = escape_sequence_parser(SnbtDecodeOptions::JAVA_1_21_5);

        assert_eq!(parser.parse("x0A"), Ok(JavaCodePoint::from_char('\n')));
        assert_eq!(parser.parse("u2603"), Ok(JavaCodePoint::from_char('☃')));
        assert_eq!(parser.parse("U00002603"), Ok(JavaCodePoint::from_char('☃')));
        assert_eq!(
            parser.parse("N{Snowman}"),
            Ok(JavaCodePoint::from_char('☃'))
        );
        assert_eq!(
            parser.parse("udbf4"),
            Ok(JavaCodePoint::from_u32(0xdbf4).unwrap())
        );
        assert_eq!(
            parser.parse("U0000dbf4"),
            Ok(JavaCodePoint::from_u32(0xdbf4).unwrap())
        );

        assert!(parser.parse("x000A").is_err());
        assert!(parser.parse("u0A").is_err());
        assert!(parser.parse("U").is_err());
        assert!(parser.parse("N{Fake Emoji}").is_err());
    }
}
