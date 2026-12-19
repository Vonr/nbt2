//! Parsers for NBT compounds.

use std::borrow::Cow;

use winnow::{
    combinator::fail,
    error::{ContextError, StrContext},
    prelude::*,
    token::any,
};

use crate::{
    OwnedTag, TagType,
    nbt::{
        NbtDecodeOptions,
        parsers::{
            arrays, compound, list,
            numeric::{self},
            string::{self, string_parser},
        },
    },
    tag::CowTag,
    util::compound::deduplicate_compound,
};

/// Parses an NBT compound.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::compound_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = compound_parser(NbtDecodeOptions::JAVA_1_21_5, false);
///
/// let result = parser.parse(&[
///     TagType::Byte as u8, // Value Type
///     0, 4, // Key length, unsigned, big endian
///     b'b', b'y', b't', b'e', // Key
///     10, // Value
///
///     TagType::Int as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'i', b'n', b't', // Key
///     0, 0, 0, 20, // Value, big endian
///
///     TagType::ByteArray as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'b', b'a', b'r', // Key
///     0, 0, 0, 4, // Byte array length
///     1, 2, 3, 4, // Byte array elements
///
///     TagType::End as u8, // Terminator
/// ]).unwrap();
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
/// ```
pub fn compound_parser<'s>(
    options: NbtDecodeOptions,
    in_list: bool,
) -> impl Parser<&'s [u8], Vec<(Cow<'s, str>, CowTag<'s>)>, ContextError> {
    move |input: &mut &'s [u8]| {
        let mut contents = Vec::new();

        let mut hetero = false;

        loop {
            let tag = any
                .try_map(|b| TagType::try_from_options(b, options))
                .parse_next(input)?;

            if tag == TagType::End {
                break;
            }

            let key = string_parser(options)
                .verify(|s: &str| (options.heterogeneous_lists && in_list) || !s.is_empty())
                .parse_next(input)?;

            let value = match tag {
                TagType::Byte => numeric::byte_parser(options)
                    .map(OwnedTag::Byte)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::Short => numeric::short_parser(options)
                    .map(OwnedTag::Short)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::Int => numeric::int_parser(options)
                    .map(OwnedTag::Int)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::Long => numeric::long_parser(options)
                    .map(OwnedTag::Long)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::Float => numeric::float_parser(options)
                    .map(OwnedTag::Float)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::Double => numeric::double_parser(options)
                    .map(OwnedTag::Double)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::ByteArray => arrays::byte_array_parser(options, None)
                    .map(|a| match a {
                        Cow::Owned(v) => CowTag::Owned(v.into()),
                        Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                    })
                    .parse_next(input),
                TagType::String => string::string_parser(options)
                    .map(|a| match a {
                        Cow::Owned(v) => CowTag::Owned(v.into()),
                        Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                    })
                    .parse_next(input),
                TagType::List => list::list_parser(options)
                    .map(CowTag::from)
                    .parse_next(input),
                TagType::Compound => compound::compound_parser(options, false)
                    .map(|a| a.into_iter().map(|(k, v)| (k.into_owned(), v.into_owned())))
                    .map(OwnedTag::from_iter)
                    .map(CowTag::Owned)
                    .parse_next(input),
                TagType::IntArray => arrays::int_array_parser(options, None)
                    .map(|a| match a {
                        Cow::Owned(v) => CowTag::Owned(v.into()),
                        Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                    })
                    .parse_next(input),
                TagType::LongArray => arrays::long_array_parser(options, None)
                    .map(|a| match a {
                        Cow::Owned(v) => CowTag::Owned(v.into()),
                        Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                    })
                    .parse_next(input),
                _ => fail.parse_next(input),
            }?;

            if in_list {
                if hetero {
                    let mut e = ContextError::from_input(input);
                    e.push(StrContext::Expected(
                        "singleton compound for heterogeneous lists".into(),
                    ));
                    return Err(e);
                }

                if key.is_empty() {
                    if !contents.is_empty() {
                        let mut e = ContextError::from_input(input);
                        e.push(StrContext::Expected(
                            "singleton compound for heterogeneous lists".into(),
                        ));
                        return Err(e);
                    }
                    hetero = true;
                }
            }

            contents.push((key, value));
        }

        if options.deduplicate_compounds {
            deduplicate_compound(&mut contents);
        }

        Ok(contents)
    }
}

/// Parses a root NBT compound.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::root_compound_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = root_compound_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// let (name, result) = parser.parse(&[
///     TagType::Compound as u8, // Header
///     0, 0, // Root name length, big endian
///     // Root name (empty)
///
///     TagType::Byte as u8, // Value Type
///     0, 4, // Key length, unsigned, big endian
///     b'b', b'y', b't', b'e', // Key
///     10, // Value
///
///     TagType::Int as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'i', b'n', b't', // Key
///     0, 0, 0, 20, // Value, big endian
///
///     TagType::ByteArray as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'b', b'a', b'r', // Key
///     0, 0, 0, 4, // Byte array length
///     1, 2, 3, 4, // Byte array elements
///
///     TagType::End as u8, // Terminator
/// ]).unwrap();
///
/// assert!(name.is_empty());
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
/// ```
pub fn root_compound_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], (Cow<'s, str>, Vec<(Cow<'s, str>, CowTag<'s>)>), ContextError> {
    move |input: &mut &'s [u8]| {
        (TagType::Compound as u8).parse_next(input)?;
        let key = string_parser(options).parse_next(input)?;
        let values = compound_parser(options, false).parse_next(input)?;

        Ok((key, values))
    }
}

/// Parses an unnamed NBT compound such as those encoded for Java's networking.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::unnamed_compound_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = unnamed_compound_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// let result = parser.parse(&[
///     TagType::Compound as u8, // Header
///
///     TagType::Byte as u8, // Value Type
///     0, 4, // Key length, unsigned, big endian
///     b'b', b'y', b't', b'e', // Key
///     10, // Value
///
///     TagType::Int as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'i', b'n', b't', // Key
///     0, 0, 0, 20, // Value, big endian
///
///     TagType::ByteArray as u8, // Value Type,
///     0, 3, // Key length, unsigned, big endian
///     b'b', b'a', b'r', // Key
///     0, 0, 0, 4, // Byte array length
///     1, 2, 3, 4, // Byte array elements
///
///     TagType::End as u8, // Terminator
/// ]).unwrap();
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
/// ```
pub fn unnamed_compound_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], Vec<(Cow<'s, str>, CowTag<'s>)>, ContextError> {
    move |input: &mut &'s [u8]| {
        (TagType::Compound as u8).parse_next(input)?;
        compound_parser(options, false).parse_next(input)
    }
}
