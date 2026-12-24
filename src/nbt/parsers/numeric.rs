//! Parsers for NBT numbers.

use winnow::combinator::trace;
use winnow::error::ContextError;
use winnow::prelude::*;
use winnow::token::any;

use crate::nbt::NbtDecodeOptions;
use crate::nbt::parsers::take_array;

/// Parses an NBT byte.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::byte_parser;
/// use ::nbt2::prelude::*;
///
/// for n in i8::MIN..=i8::MAX {
///     let bytes = n.to_be_bytes();
///     assert_eq!(byte_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(n));
/// }
/// ```
#[allow(unused_variables)]
#[must_use]
pub fn byte_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], i8, ContextError> {
    trace("byte", move |input: &mut &'s [u8]| {
        any.map(u8::cast_signed).parse_next(input)
    })
}

/// Parses an NBT short.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::short_parser;
/// use ::nbt2::prelude::*;
///
/// for n in i16::MIN..=i16::MAX {
///     let bytes = n.to_be_bytes();
///     assert_eq!(short_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(n));
/// }
/// ```
#[must_use]
pub fn short_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], i16, ContextError> {
    trace("byte", move |input: &mut &'s [u8]| {
        take_array::<{ std::mem::size_of::<i16>() }>
            .map(|n| match options.little_endian {
                true => i16::from_le_bytes(n),
                false => i16::from_be_bytes(n),
            })
            .parse_next(input)
    })
}

/// Parses an NBT int.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::int_parser;
/// use ::nbt2::prelude::*;
///
/// for n in (i32::MIN..=i32::MAX).step_by(u16::MAX.into()) {
///     let bytes = n.to_be_bytes();
///     assert_eq!(int_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(n));
/// }
/// ```
#[must_use]
pub fn int_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], i32, ContextError> {
    trace("int", move |input: &mut &'s [u8]| {
        take_array::<{ std::mem::size_of::<i32>() }>
            .map(|n| match options.little_endian {
                true => i32::from_le_bytes(n),
                false => i32::from_be_bytes(n),
            })
            .parse_next(input)
    })
}

/// Parses an NBT long.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::long_parser;
/// use ::nbt2::prelude::*;
///
/// for n in (i64::MIN..=i64::MAX).step_by((1_u64 << 48) as usize) {
///     let bytes = n.to_be_bytes();
///     assert_eq!(long_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(n));
/// }
/// ```
#[must_use]
pub fn long_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], i64, ContextError> {
    trace("long", move |input: &mut &'s [u8]| {
        take_array::<{ std::mem::size_of::<i64>() }>
            .map(|n| match options.little_endian {
                true => i64::from_le_bytes(n),
                false => i64::from_be_bytes(n),
            })
            .parse_next(input)
    })
}

/// Parses an NBT float.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::float_parser;
/// use ::nbt2::prelude::*;
///
/// for n in (i32::MIN..=i32::MAX).step_by(1 << 16) {
///     let bytes = n.to_be_bytes();
///     let expected = f32::from_be_bytes(bytes);
///     if expected.is_nan() {
///         continue;
///     }
///     assert_eq!(float_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(expected));
/// }
/// ```
#[must_use]
pub fn float_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], f32, ContextError> {
    trace("float", move |input: &mut &'s [u8]| {
        take_array::<{ std::mem::size_of::<f32>() }>
            .map(|n| match options.little_endian {
                true => f32::from_le_bytes(n),
                false => f32::from_be_bytes(n),
            })
            .parse_next(input)
    })
}

/// Parses an NBT double.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::double_parser;
/// use ::nbt2::prelude::*;
///
/// for n in (i64::MIN..=i64::MAX).step_by((1_u64 << 48) as usize) {
///     let bytes = n.to_be_bytes();
///     let expected = f64::from_be_bytes(bytes);
///     if expected.is_nan() {
///         continue;
///     }
///     assert_eq!(double_parser(NbtDecodeOptions::JAVA_1_21_5).parse(&bytes), Ok(expected));
/// }
/// ```
#[must_use]
pub fn double_parser<'s>(options: NbtDecodeOptions) -> impl Parser<&'s [u8], f64, ContextError> {
    trace("double", move |input: &mut &'s [u8]| {
        take_array::<{ std::mem::size_of::<f64>() }>
            .map(|n| match options.little_endian {
                true => f64::from_le_bytes(n),
                false => f64::from_be_bytes(n),
            })
            .parse_next(input)
    })
}
