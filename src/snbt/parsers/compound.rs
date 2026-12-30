//! Parsers for SNBT compounds.

use std::borrow::Cow;

use nbt2_java_string::SmallJavaStr;
use winnow::{
    combinator::{opt, trace},
    error::ContextError,
    prelude::*,
};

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
/// # use ::std::borrow::Cow;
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
/// assert_eq!(&*decoded[0].0, "key");
/// assert_eq!(decoded[0].1, OwnedTag::String("value".into()));
///
/// assert!(parser.parse("{,}").is_err());
///
/// let mut parser = compound_parser(SnbtDecodeOptions::JAVA_1_12_0);
/// assert!(parser.parse("{'single': 'quotes'}").is_err());
/// ```
#[must_use]
pub fn compound_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Vec<(Cow<'s, SmallJavaStr>, OwnedTag)>, ContextError> {
    trace("compound", move |input: &mut &'s str| {
        '{'.parse_next(input)?;

        let mut contents = Vec::new();

        loop {
            let entry = opt(trace("entry", |input: &mut &'s str| {
                ws.parse_next(input)?;

                let key = string_parser(options)
                    .verify(|s: &Cow<'_, SmallJavaStr>| !s.is_empty())
                    .parse_next(input)?;

                ws.parse_next(input)?;
                ':'.parse_next(input)?;
                ws.parse_next(input)?;

                let value = snbt_parser(options).parse_next(input)?;

                ws.parse_next(input)?;

                Ok((key, value))
            }))
            .parse_next(input)?;

            if let Some(entry) = entry {
                contents.push(entry);
            } else {
                break;
            }

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !contents.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }
        ws.parse_next(input)?;
        '}'.parse_next(input)?;

        if options.deduplicate_compounds {
            deduplicate_compound(&mut contents);
        }

        Ok(contents)
    })
}
