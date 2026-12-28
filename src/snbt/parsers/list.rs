//! Parsers for SNBT lists.

use winnow::{combinator::trace, error::ContextError, prelude::*};

use crate::{
    list::OwnedList,
    snbt::SnbtDecodeOptions,
    snbt::parsers::{snbt_parser, ws},
};

/// Parses an SNBT list.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::list_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = list_parser(SnbtDecodeOptions::JAVA_1_21_5);
/// let result = parser.parse(&mut "[1B, 0b10s, 3, 0x4L, 0.5E1f, 0.06E2]");
/// assert_eq!(result, Ok(OwnedList::Compound(vec![
///     vec![("".into(), OwnedTag::Byte(1))],
///     vec![("".into(), OwnedTag::Short(2))],
///     vec![("".into(), OwnedTag::Int(3))],
///     vec![("".into(), OwnedTag::Long(4))],
///     vec![("".into(), OwnedTag::Float(5_f32))],
///     vec![("".into(), OwnedTag::Double(6_f64))],
/// ])));
/// ```
#[must_use]
pub fn list_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, OwnedList, ContextError> {
    trace("list", move |input: &mut &'s str| {
        '['.parse_next(input)?;

        let mut list: OwnedList = OwnedList::End(Vec::new());

        loop {
            ws.parse_next(input)?;
            if matches!(input.peek_token(), Some(']')) {
                break;
            }

            list.push(snbt_parser(options).parse_next(input)?);

            ws.parse_next(input)?;

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !list.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(list)
    })
}
