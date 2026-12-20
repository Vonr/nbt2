//! Parsers for SNBT.

use std::borrow::Cow;

use winnow::ascii::Caseless;
use winnow::combinator::*;
use winnow::error::ContextError;
use winnow::error::StrContext;
use winnow::prelude::*;
use winnow::token::*;

use crate::OwnedTag;
use crate::snbt::SnbtDecodeOptions;

pub mod arrays;
pub mod compound;
pub mod list;
pub mod numeric;
pub mod operators;
pub mod strings;

pub use arrays::{byte_array_parser, int_array_parser, long_array_parser};
pub use compound::compound_parser;
pub use list::list_parser;
pub use numeric::{
    byte_parser, double_parser, float_parser, floating_parser, int_parser, integral_parser,
    long_parser, short_parser,
};
pub use operators::{bool_operator_parser, uuid_operator_parser};
pub use strings::{quoted_string_parser, string_parser, unquoted_string_parser};

/// Parses an SNBT tag.
///
/// # Examples
///
/// ```
/// use ::nbt2::prelude::*;
///
/// let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse("{}"), Ok(OwnedTag::Compound(Vec::new())));
///
/// assert_eq!(parser.parse(r#""quoted""#), Ok(OwnedTag::String("quoted".into())));
/// assert_eq!(parser.parse("unquoted"), Ok(OwnedTag::String("unquoted".into())));
///
/// assert_eq!(parser.parse("10L"), Ok(OwnedTag::Long(10)));
/// assert_eq!(parser.parse("21"), Ok(OwnedTag::Int(21)));
/// assert_eq!(parser.parse("4.2"), Ok(OwnedTag::Double(4.2)));
/// assert_eq!(parser.parse("3.14f"), Ok(OwnedTag::Float(3.14f32)));
/// assert_eq!(parser.parse("0b"), Ok(OwnedTag::Byte(0)));
/// assert_eq!(parser.parse("1s"), Ok(OwnedTag::Short(1)));
/// assert_eq!(parser.parse("2i"), Ok(OwnedTag::Int(2)));
/// assert_eq!(parser.parse("3"), Ok(OwnedTag::Int(3)));
/// assert_eq!(parser.parse("4l"), Ok(OwnedTag::Long(4)));
/// assert_eq!(parser.parse("5f"), Ok(OwnedTag::Float(5_f32)));
/// assert_eq!(parser.parse("6d"), Ok(OwnedTag::Double(6_f64)));
///
/// assert_eq!(parser.parse("false"), Ok(OwnedTag::Byte(0)));
/// assert_eq!(parser.parse("true"), Ok(OwnedTag::Byte(1)));
/// ```
pub fn snbt_parser<'s>(options: SnbtDecodeOptions) -> impl Parser<&'s str, OwnedTag, ContextError> {
    move |input: &mut &str| {
        delimited(
            ws,
            alt((
                dispatch! { peek(any);
                    '.' => floating_parser(options)
                        .context(StrContext::Label("floating point number"))
                        .map(OwnedTag::from),
                    c if c.is_ascii_digit() || c == '-' => alt((
                        integral_parser(options)
                            .context(StrContext::Label("integral number"))
                            .map(OwnedTag::from),
                        floating_parser(options)
                            .context(StrContext::Label("floating point number"))
                            .map(OwnedTag::from),
                    )),
                    '[' => alt((
                        trace("array", dispatch! { peek(('[', ws, one_of(('b', 'B', 'i', 'I', 'l', 'L')), ws, ';').map(|(_, _, ty, _, _)| ty));
                            'b' | 'B' => byte_array_parser(options)
                                .context(StrContext::Label("byte array"))
                                .map(OwnedTag::ByteArray),
                            'i' | 'I' => int_array_parser(options)
                                .context(StrContext::Label("int array"))
                                .map(OwnedTag::IntArray),
                            'l' | 'L' => long_array_parser(options)
                                .context(StrContext::Label("long array"))
                                .map(OwnedTag::LongArray),
                            _ => fail.context(StrContext::Label("array")),
                        }),
                        list_parser(options)
                                .context(StrContext::Label("list"))
                                .map(OwnedTag::List)
                    )),
                    '{' => compound_parser(options)
                        .context(StrContext::Label("compound"))
                        .map(|compound| {
                            compound
                                .into_iter()
                                .map(|(k, v)| (k.into_owned(), v))
                                .collect()
                        })
                        .map(OwnedTag::Compound),
                    't' => Caseless("true").value(OwnedTag::Byte(1)),
                    'f' => Caseless("false").value(OwnedTag::Byte(0)),
                    'b' => bool_operator_parser(options)
                        .context(StrContext::Label("bool operator"))
                        .map(|v| OwnedTag::Byte(if v { 1 } else { 0 })),
                    'u' => uuid_operator_parser(options)
                        .context(StrContext::Label("uuid operator"))
                        .map(|v| OwnedTag::IntArray(v.into())),
                    _ => fail.context(StrContext::Label("tag"))
                        .context(StrContext::Expected("integral".into()))
                        .context(StrContext::Expected("float".into()))
                        .context(StrContext::Expected("bool operator".into()))
                        .context(StrContext::Expected("uuid operator".into()))
                        .context(StrContext::Expected("compound".into())),
                },
                string_parser(options)
                    .context(StrContext::Label("string"))
                    .map(Cow::into_owned)
                    .map(OwnedTag::String),
            )),
            ws,
        )
        .parse_next(input)
    }
}

pub(crate) fn ws<'s>(s: &mut &'s str) -> winnow::Result<()> {
    repeat(
        ..,
        alt((
            literal::<char, &'s str, winnow::error::ContextError>(' '),
            literal('\t'),
            literal('\n'),
            literal("\r\n"),
        )),
    )
    .parse_next(s)
}
