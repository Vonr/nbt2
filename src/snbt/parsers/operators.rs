//! Parsers for SNBT operators.

use winnow::{
    ascii::{Caseless, hex_digit1},
    combinator::{alt, fail, trace},
    error::{ContextError, FromExternalError, StrContext},
    prelude::*,
    token::one_of,
};

use crate::snbt::{
    SnbtDecodeOptions,
    parsers::{
        numeric::{floating_parser, integral_parser},
        ws,
    },
};

/// Parses a `bool(num) -> byte` operator, which converts a number to a byte
/// representing whether it is not equal to `0`.
///
/// # Examples
/// ```
/// # use ::nbt2::snbt::parsers::bool_operator_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = bool_operator_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(parser.parse(r#"bool(true)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(false)"#), Ok(false));
///
/// assert_eq!(parser.parse(r#"bool(0b)"#), Ok(false));
/// assert_eq!(parser.parse(r#"bool(1s)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(2i)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(3l)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(4)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(5f)"#), Ok(true));
/// assert_eq!(parser.parse(r#"bool(6d)"#), Ok(true));
///
/// ```
#[must_use]
pub fn bool_operator_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, bool, ContextError> {
    trace("bool operator", move |input: &mut &'s str| {
        if !options.bool_operator {
            fail.context(StrContext::Label(
                "type (support for bool operator not enabled)",
            ))
            .parse_next(input)?;
        }

        "bool(".parse_next(input)?;
        ws.parse_next(input)?;

        let v = alt((
            Caseless("true").value(true),
            Caseless("false").value(false),
            integral_parser(options).map(|n| i64::from(n) != 0),
            floating_parser(options).map(|n| f64::from(n) != 0_f64),
        ))
        .parse_next(input)?;

        ws.parse_next(input)?;
        ')'.parse_next(input)?;

        Ok(v)
    })
}

/// Parses a `uuid(str) -> [I; 4]` operator which converts a UUID string into an `[i32; 4]`
///
/// # Examples
/// ```
/// # use ::nbt2::snbt::parsers::uuid_operator_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = uuid_operator_parser(SnbtDecodeOptions::JAVA_1_21_5);
///
/// let decoded = parser.parse(r#"uuid("7c3be0c5-6abd-4fa5-b3f1-0634daa981df")"#).unwrap();
/// assert_eq!(decoded, [2084298949, 1790791589, -1276049868, -626425377]);
///
/// let decoded = parser.parse(r#"uuid("7c3be0c5-6abd-4fa5-b3f1-634daa981df")"#).unwrap();
/// assert_eq!(decoded, [2084298949, 1790791589, -1276049868, -626425377]);
///
/// let decoded = parser.parse(r#"uuid("7-c3be0c5-6abd4fa5b3f10634-daa981d-f")"#).unwrap();
/// assert_eq!(decoded, [7, -523958732, -1742929920, 15]);
/// ```
#[must_use]
pub fn uuid_operator_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, [i32; 4], ContextError> {
    trace("uuid operator", move |input: &mut &'s str| {
        if !options.bool_operator {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Label(
                "type (support for uuid operator not enabled)",
            ));
            return Err(e);
        }

        "uuid(".parse_next(input)?;
        ws.parse_next(input)?;

        let mut quote = one_of(('\'', '"')).parse_next(input)?;

        let s_1 = hex_digit1.parse_next(input)?;
        '-'.parse_next(input)?;
        let s_2 = hex_digit1.parse_next(input)?;
        '-'.parse_next(input)?;
        let s_3 = hex_digit1.parse_next(input)?;
        '-'.parse_next(input)?;
        let s_4 = hex_digit1.parse_next(input)?;
        '-'.parse_next(input)?;
        let s_5 = hex_digit1.parse_next(input)?;

        quote.parse_next(input)?;

        if s_1.len() + s_2.len() + s_3.len() + s_4.len() + s_5.len() > 32 {
            fail.context(StrContext::Expected("at most 32 hex digits".into()))
                .parse_next(input)?;
        }

        ws.parse_next(input)?;
        ')'.parse_next(input)?;

        let mut msb = u64::from_str_radix(s_1, 16)
            .map_err(|e| ContextError::from_external_error(input, e))?
            & 0xFFFF_FFFF;
        msb <<= 16;
        msb |= u64::from_str_radix(s_2, 16)
            .map_err(|e| ContextError::from_external_error(input, e))?
            & 0xFFFF;
        msb <<= 16;
        msb |= u64::from_str_radix(s_3, 16)
            .map_err(|e| ContextError::from_external_error(input, e))?
            & 0xFFFF;

        let mut lsb = u64::from_str_radix(s_4, 16)
            .map_err(|e| ContextError::from_external_error(input, e))?
            & 0xFFFF;
        lsb <<= 48;
        lsb |= u64::from_str_radix(s_5, 16)
            .map_err(|e| ContextError::from_external_error(input, e))?
            & 0xFFFF_FFFF_FFFF;

        let [a, b] = bytemuck::cast(msb.to_be_bytes());
        let [c, d] = bytemuck::cast(lsb.to_be_bytes());

        Ok([a, b, c, d].map(i32::from_be_bytes))
    })
}
