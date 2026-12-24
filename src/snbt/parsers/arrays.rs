//! Parsers for SNBT arrays.

use winnow::{
    combinator::{delimited, opt, trace},
    error::{ContextError, StrContext},
    prelude::*,
    token::one_of,
};

use crate::{
    snbt::SnbtDecodeOptions,
    snbt::parsers::{
        numeric::{byte_parser, int_parser, long_parser},
        ws,
    },
};

/// Parses an SNBT byte array.
///
/// # Examples
///
/// ```
/// # use ::nbt2::winnow::Parser;
/// # use ::nbt2::snbt::parsers::byte_array_parser;
/// # use ::nbt2::snbt::SnbtDecodeOptions;
///
/// let mut parser = byte_array_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse("[B; 0b, 0b1, 0b10b, 0x3, 0x4sb, 0b101ub]"), Ok(vec![0, 1, 2, 3, 4, 5]));
/// ```
#[must_use]
pub fn byte_array_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Vec<i8>, ContextError> {
    move |input: &mut &'s str| {
        '['.parse_next(input)?;
        ws.parse_next(input)?;
        one_of(('b', 'B')).parse_next(input)?;
        ws.parse_next(input)?;
        ';'.parse_next(input)?;
        ws.parse_next(input)?;

        let mut numbers = Vec::new();
        loop {
            let num = opt(trace(
                "element",
                delimited(ws, byte_parser(options, true), ws),
            ))
            .parse_next(input)?;

            if let Some(num) = num {
                numbers.push(num);
            } else {
                break;
            }

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !numbers.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(numbers)
    }
}

/// Parses an SNBT int array.
///
/// # Examples
///
/// ```
/// # use ::nbt2::winnow::Parser;
/// # use ::nbt2::snbt::parsers::int_array_parser;
/// # use ::nbt2::snbt::SnbtDecodeOptions;
///
/// let mut parser = int_array_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse("[I; 0i, 0b1, 0b10i, 0x3, 0x4I, 5si]"), Ok(vec![0, 1, 2, 3, 4, 5]));
/// ```
#[must_use]
pub fn int_array_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Vec<i32>, ContextError> {
    move |input: &mut &'s str| {
        if !options.int_arrays {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Label(
                "type (support for int arrays not enabled)",
            ));
            return Err(e);
        }

        '['.parse_next(input)?;
        ws.parse_next(input)?;
        one_of(('i', 'I')).parse_next(input)?;
        ws.parse_next(input)?;
        ';'.parse_next(input)?;
        ws.parse_next(input)?;

        let mut numbers = Vec::new();
        loop {
            let num = opt(trace(
                "element",
                delimited(ws, int_parser(options, true), ws),
            ))
            .parse_next(input)?;

            if let Some(num) = num {
                numbers.push(num);
            } else {
                break;
            }

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !numbers.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(numbers)
    }
}

/// Parses an SNBT long array
///
/// # Examples
///
/// ```
/// # use ::nbt2::winnow::Parser;
/// # use ::nbt2::snbt::parsers::long_array_parser;
/// # use ::nbt2::snbt::SnbtDecodeOptions;
///
/// let mut parser = long_array_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse("[L; 0l, 0b1, 0b10l, 0x3, 0x4L, 5sl]"), Ok(vec![0, 1, 2, 3, 4, 5]));
/// ```
#[must_use]
pub fn long_array_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Vec<i64>, ContextError> {
    move |input: &mut &'s str| {
        if !options.long_arrays {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Label(
                "type (support for long arrays not enabled)",
            ));
            return Err(e);
        }

        '['.parse_next(input)?;
        ws.parse_next(input)?;
        one_of(('l', 'L')).parse_next(input)?;
        ws.parse_next(input)?;
        ';'.parse_next(input)?;
        ws.parse_next(input)?;

        let mut numbers = Vec::new();
        loop {
            let num = opt(trace(
                "element",
                delimited(ws, long_parser(options, true), ws),
            ))
            .parse_next(input)?;

            if let Some(num) = num {
                numbers.push(num);
            } else {
                break;
            }

            if let Err(()) = ','.parse_next(input) {
                break;
            }
        }

        if options.trailing_commas && !numbers.is_empty() {
            ws.parse_next(input)?;
            let (Ok(_) | Err(())) = ','.parse_next(input);
        }

        ws.parse_next(input)?;
        ']'.parse_next(input)?;

        Ok(numbers)
    }
}
