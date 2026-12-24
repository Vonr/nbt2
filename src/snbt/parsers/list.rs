//! Parsers for SNBT lists.

use winnow::{
    combinator::trace,
    error::{ContextError, StrContext},
    prelude::*,
};

use crate::{
    OwnedTag,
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

        let mut elements: OwnedList = OwnedList::End(Vec::new());

        loop {
            ws.parse_next(input)?;
            if matches!(input.peek_token(), Some(']')) {
                break;
            }

            let elem = snbt_parser(options).parse_next(input)?;

            use OwnedList as L;
            use OwnedTag as E;

            match (&mut elements, elem) {
                (L::End(list), E::End) => list.push(()),
                (L::End(_), E::Byte(v)) => elements = OwnedList::Byte(vec![v]),
                (L::End(_), E::Short(v)) => elements = OwnedList::Short(vec![v]),
                (L::End(_), E::Int(v)) => elements = OwnedList::Int(vec![v]),
                (L::End(_), E::Long(v)) => elements = OwnedList::Long(vec![v]),
                (L::End(_), E::Float(v)) => elements = OwnedList::Float(vec![v]),
                (L::End(_), E::Double(v)) => elements = OwnedList::Double(vec![v]),
                (L::End(_), E::ByteArray(v)) => elements = L::ByteArray(vec![v]),
                (L::End(_), E::String(v)) => elements = OwnedList::String(vec![v]),
                (L::End(_), E::List(v)) => elements = OwnedList::List(vec![v]),
                (L::End(_), E::Compound(v)) => elements = L::Compound(vec![v]),
                (L::End(_), E::IntArray(v)) => elements = L::IntArray(vec![v]),
                (L::End(_), E::LongArray(v)) => elements = L::LongArray(vec![v]),
                (L::Byte(list), E::Byte(v)) => list.push(v),
                (L::Short(list), E::Short(v)) => list.push(v),
                (L::Int(list), E::Int(v)) => list.push(v),
                (L::Long(list), E::Long(v)) => list.push(v),
                (L::Float(list), E::Float(v)) => list.push(v),
                (L::Double(list), E::Double(v)) => list.push(v),
                (L::ByteArray(list), E::ByteArray(v)) => list.push(v),
                (L::String(list), E::String(v)) => list.push(v),
                (L::List(list), E::List(v)) => list.push(v),
                (L::Compound(list), E::Compound(v)) => list.push(v),
                (L::IntArray(list), E::IntArray(v)) => list.push(v),
                (L::LongArray(list), E::LongArray(v)) => list.push(v),
                (L::Compound(list), elem) => {
                    if !options.heterogeneous_lists {
                        let mut e = ContextError::from_input(input);
                        e.push(StrContext::Label(
                            "type (support for heterogeneous lists not enabled)",
                        ));
                        return Err(e);
                    }
                    list.push(elem.wrap());
                }
                (_, elem) => {
                    if !options.heterogeneous_lists {
                        let mut e = ContextError::from_input(input);
                        e.push(StrContext::Label(
                            "type (support for heterogeneous lists not enabled)",
                        ));
                        return Err(e);
                    }
                    let mut new_elements = elements.into_heterogeneous();
                    new_elements.push(elem.wrap());
                    elements = new_elements.into();
                }
            }

            ws.parse_next(input)?;

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !elements.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(elements)
    })
}
