//! Parsers for SNBT compounds.

use std::borrow::Cow;

use winnow::{combinator::*, error::ContextError, prelude::*};

use crate::{
    OwnedTag,
    snbt::{
        SnbtDecodeOptions,
        parsers::{snbt_parser, strings::string_parser, ws},
    },
    util::compound::deduplicate_compound,
};

/// Parses an SNBT compound.
///
/// # Examples
/// ```
/// # use ::nbt2::snbt::parsers::compound_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = compound_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// let decoded = parser.parse("{}").unwrap();
/// assert!(decoded.is_empty());
///
/// let decoded = parser.parse(r#"{'key': value,}"#).unwrap();
/// assert_eq!(decoded.len(), 1);
/// assert_eq!(decoded[0].0, "key");
/// assert_eq!(decoded[0].1, OwnedTag::String("value".into()));
///
/// assert!(parser.parse("{,}").is_err());
///
/// let mut parser = compound_parser(SnbtDecodeOptions::JAVA_1_12_0);
/// assert!(parser.parse("{'single': 'quotes'}").is_err());
/// ```
pub fn compound_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Vec<(Cow<'s, str>, OwnedTag)>, ContextError> {
    trace("compound", move |input: &mut &'s str| {
        '{'.parse_next(input)?;

        let mut key_parser = string_parser(options).verify(|s: &Cow<'_, str>| !s.is_empty());

        let mut contents: Vec<_> = separated(
            ..,
            seq!(
                _: ws,
                key_parser,
                _: ws,
                _: ':',
                _: ws,
                snbt_parser(options),
                _: ws,
            ),
            ',',
        )
        .parse_next(input)?;

        if options.trailing_commas && !contents.is_empty() {
            ws.parse_next(input)?;
            opt(',').parse_next(input)?;
        }
        ws.parse_next(input)?;
        '}'.parse_next(input)?;

        if options.deduplicate_compounds {
            deduplicate_compound(&mut contents);
        }

        Ok(contents)
    })
}
