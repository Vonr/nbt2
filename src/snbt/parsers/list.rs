//! Parsers for SNBT lists.

use winnow::{
    combinator::*,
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
pub fn list_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, OwnedList, ContextError> {
    trace("list", move |input: &mut &'s str| {
        '['.parse_next(input)?;

        let mut elements: OwnedList = OwnedList::End(Vec::new());
        let mut heterogeneous = false;

        loop {
            ws.parse_next(input)?;
            if matches!(input.peek_token(), Some(']')) {
                break;
            }

            let elem = snbt_parser(options).parse_next(input)?;

            if heterogeneous {
                let OwnedList::Compound(ref mut compounds) = elements else {
                    unreachable!();
                };

                compounds.push(elem.wrap());
            } else {
                match (&mut elements, elem) {
                    (OwnedList::End(list), OwnedTag::End) => list.push(()),
                    (OwnedList::End(_), OwnedTag::Byte(v)) => elements = OwnedList::Byte(vec![v]),
                    (OwnedList::End(_), OwnedTag::Short(v)) => elements = OwnedList::Short(vec![v]),
                    (OwnedList::End(_), OwnedTag::Int(v)) => elements = OwnedList::Int(vec![v]),
                    (OwnedList::End(_), OwnedTag::Long(v)) => elements = OwnedList::Long(vec![v]),
                    (OwnedList::End(_), OwnedTag::Float(v)) => elements = OwnedList::Float(vec![v]),
                    (OwnedList::End(_), OwnedTag::Double(v)) => {
                        elements = OwnedList::Double(vec![v])
                    }
                    (OwnedList::End(_), OwnedTag::ByteArray(v)) => {
                        elements = OwnedList::ByteArray(vec![v])
                    }
                    (OwnedList::End(_), OwnedTag::String(v)) => {
                        elements = OwnedList::String(vec![v])
                    }
                    (OwnedList::End(_), OwnedTag::List(v)) => elements = OwnedList::List(vec![v]),
                    (OwnedList::End(_), OwnedTag::Compound(v)) => {
                        elements = OwnedList::Compound(vec![v])
                    }
                    (OwnedList::End(_), OwnedTag::IntArray(v)) => {
                        elements = OwnedList::IntArray(vec![v])
                    }
                    (OwnedList::End(_), OwnedTag::LongArray(v)) => {
                        elements = OwnedList::LongArray(vec![v])
                    }
                    (OwnedList::Byte(list), OwnedTag::Byte(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Short(list), OwnedTag::Short(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Int(list), OwnedTag::Int(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Long(list), OwnedTag::Long(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Float(list), OwnedTag::Float(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Double(list), OwnedTag::Double(v)) => {
                        list.push(v);
                    }
                    (OwnedList::ByteArray(list), OwnedTag::ByteArray(v)) => {
                        list.push(v);
                    }
                    (OwnedList::String(list), OwnedTag::String(v)) => {
                        list.push(v);
                    }
                    (OwnedList::List(list), OwnedTag::List(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Compound(list), OwnedTag::Compound(v)) => {
                        list.push(v);
                    }
                    (OwnedList::IntArray(list), OwnedTag::IntArray(v)) => {
                        list.push(v);
                    }
                    (OwnedList::LongArray(list), OwnedTag::LongArray(v)) => {
                        list.push(v);
                    }
                    (OwnedList::Compound(list), elem) => {
                        if !options.heterogeneous_lists {
                            let mut e = ContextError::from_input(input);
                            e.push(StrContext::Label(
                                "type (support for heterogeneous lists not enabled)",
                            ));
                            return Err(e);
                        }
                        heterogeneous = true;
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
                        heterogeneous = true;
                        let mut new_elements = elements.into_heterogeneous();
                        new_elements.push(elem.wrap());
                        elements = new_elements.into();
                    }
                }
            }

            ws.parse_next(input)?;

            if opt(',').parse_next(input)?.is_none() {
                break;
            }
        }

        if options.trailing_commas && !elements.is_empty() {
            ws.parse_next(input)?;
            opt(',').parse_next(input)?;
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(elements)
    })
}
