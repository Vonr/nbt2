//! Parsers for NBT.

use std::borrow::Cow;

use nbt2_java_string::SmallJavaStr;
use winnow::{
    combinator::{fail, opt, trace},
    error::{ContextError, StrContext},
    prelude::*,
    token::{any, take},
};

use crate::{OwnedTag, TagType, nbt::NbtDecodeOptions, tag::CowTag};

pub mod arrays;
pub mod compound;
pub mod list;
pub mod numeric;
pub mod string;

#[cfg_attr(not(test), allow(unused_imports))]
pub(crate) use arrays::short_array_parser;

pub use arrays::{byte_array_parser, int_array_parser, long_array_parser};
pub use compound::{compound_parser, root_compound_parser, unnamed_compound_parser};
pub use list::list_parser;
pub use numeric::{
    byte_parser, double_parser, float_parser, int_parser, long_parser, short_parser,
};
pub use string::string_parser;

/// Parses an NBT tag.
///
/// # Examples
///
/// ```
/// use ::nbt2::prelude::*;
///
/// let mut parser = nbt_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// // End is not valid outside of Compound parsing
/// assert!(parser.parse(&[TagType::End as u8]).is_err());
///
/// // Byte
/// assert_eq!(parser.parse(&[TagType::Byte as u8, 10]), Ok(OwnedTag::from(10_i8).into()));
///
/// // Short
/// assert_eq!(parser.parse(&[TagType::Short as u8, 0, 20]), Ok(OwnedTag::from(20_i16).into()));
///
/// // Int
/// assert_eq!(parser.parse(&[TagType::Int as u8, 0, 0, 0, 30]), Ok(OwnedTag::from(30_i32).into()));
///
/// // Long
/// assert_eq!(parser.parse(&[TagType::Long as u8, 0, 0, 0, 0, 0, 0, 0, 40]), Ok(OwnedTag::from(40_i64).into()));
///
/// // Float
/// assert_eq!(parser.parse(&[TagType::Float as u8, 66, 72, 0, 0]), Ok(OwnedTag::from(50_f32).into()));
///
/// // Double
/// assert_eq!(parser.parse(&[TagType::Double as u8, 64, 78, 0, 0, 0, 0, 0, 0]), Ok(OwnedTag::from(60_f64).into()));
///
/// // Byte Array
/// assert_eq!(
///     parser.parse(&[
///         TagType::ByteArray as u8,
///         0, 0, 0, 3,
///         10,
///         20,
///         30,
///     ]),
///     Ok(BorrowedTag::ByteArray(&[10, 20, 30]).into())
/// );
///
/// // Int Array
/// assert_eq!(
///     parser.parse(&[
///         TagType::IntArray as u8,
///         0, 0, 0, 3,
///         0, 0, 0, 10,
///         0, 0, 0, 20,
///         0, 0, 0, 30,
///     ]),
///     Ok(BorrowedTag::IntArray(&[10, 20, 30]).into())
/// );
///
/// // Long Array
/// assert_eq!(
///     parser.parse(&[
///         TagType::LongArray as u8,
///         0, 0, 0, 3,
///         0, 0, 0, 0, 0, 0, 0, 10,
///         0, 0, 0, 0, 0, 0, 0, 20,
///         0, 0, 0, 0, 0, 0, 0, 30,
///     ]),
///     Ok(BorrowedTag::LongArray(&[10, 20, 30]).into())
/// );
///
/// // String
/// assert_eq!(
///     parser.parse(&[
///         TagType::String as u8,
///         0, 11,
///         b'h', b'e', b'l', b'l', b'o', b' ', b'w', b'o', b'r', b'l', b'd',
///     ]),
///     Ok(BorrowedTag::String("hello world".into()).into())
/// );
///
/// // List
/// assert_eq!(
///     parser.parse(&[
///         TagType::List as u8,
///         TagType::Short as u8,
///         0, 0, 0, 3,
///         0, 10,
///         0, 20,
///         0, 30,
///     ]),
///     Ok(BorrowedTag::List(BorrowedList::Short(&[10, 20, 30])).into())
/// );
///
/// // Compound
/// assert_eq!(
///     parser.parse(&[
///         TagType::Compound as u8,
///         TagType::Byte as u8,
///         0, 1,
///         b'a',
///         10,
///
///         TagType::Short as u8,
///         0, 1,
///         b'b',
///         0, 20,
///
///         TagType::Int as u8,
///         0, 1,
///         b'c',
///         0, 0, 0, 30,
///
///         TagType::End as u8,
///     ]),
///     Ok(OwnedTag::Compound(vec![
///         ("a".into(), OwnedTag::from(10_i8).into()),
///         ("b".into(), OwnedTag::from(20_i16).into()),
///         ("c".into(), OwnedTag::from(30_i32).into()),
///     ]).into())
/// );
///
/// ```
#[must_use]
pub fn nbt_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], CowTag<'s>, ContextError> {
    trace("nbt", move |input: &mut &'s [u8]| {
        let tag_type = any
            .try_map(|b| TagType::try_from_options(b, options))
            .parse_next(input)?;

        untagged_nbt_parser(options, tag_type).parse_next(input)
    })
}

/// Parses an untagged NBT tag.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::untagged_nbt_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = untagged_nbt_parser(NbtDecodeOptions::JAVA_1_21_5, TagType::Compound);
///
/// assert_eq!(
///     parser.parse(&[
///         TagType::Byte as u8,
///         0, 1,
///         b'a',
///         10,
///
///         TagType::Short as u8,
///         0, 1,
///         b'b',
///         0, 20,
///
///         TagType::Int as u8,
///         0, 1,
///         b'c',
///         0, 0, 0, 30,
///
///         TagType::End as u8,
///     ]),
///     Ok(OwnedTag::Compound(vec![
///         ("a".into(), OwnedTag::from(10_i8).into()),
///         ("b".into(), OwnedTag::from(20_i16).into()),
///         ("c".into(), OwnedTag::from(30_i32).into()),
///     ]).into())
/// );
///
/// ```
#[must_use]
pub fn untagged_nbt_parser<'s>(
    options: NbtDecodeOptions,
    tag_type: TagType,
) -> impl Parser<&'s [u8], CowTag<'s>, ContextError> {
    trace("tag", move |input: &mut &'s [u8]| match tag_type {
        TagType::Byte => (numeric::byte_parser(options)
            .context(StrContext::Label("byte"))
            .map(OwnedTag::Byte)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::Short => (numeric::short_parser(options)
            .context(StrContext::Label("short"))
            .map(OwnedTag::Short)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::Int => (numeric::int_parser(options)
            .context(StrContext::Label("int"))
            .map(OwnedTag::Int)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::Long => (numeric::long_parser(options)
            .context(StrContext::Label("long"))
            .map(OwnedTag::Long)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::Float => (numeric::float_parser(options)
            .context(StrContext::Label("float"))
            .map(OwnedTag::Float)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::Double => (numeric::double_parser(options)
            .context(StrContext::Label("double"))
            .map(OwnedTag::Double)
            .map(CowTag::Owned))
        .parse_next(input),
        TagType::ByteArray => (arrays::byte_array_parser(options, None)
            .context(StrContext::Label("byte array"))
            .map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }))
        .parse_next(input),
        TagType::String => (string::string_parser(options)
            .context(StrContext::Label("string"))
            .map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }))
        .parse_next(input),
        TagType::List => (list::list_parser(options)
            .context(StrContext::Label("list"))
            .map(CowTag::from))
        .parse_next(input),
        TagType::Compound => (compound::compound_parser(options)
            .context(StrContext::Label("compound"))
            .map(|v| {
                CowTag::Owned(
                    v.into_iter()
                        .map(|(k, v)| (k.into_owned(), v.into_owned()))
                        .collect(),
                )
            }))
        .parse_next(input),
        TagType::IntArray => (arrays::int_array_parser(options, None)
            .context(StrContext::Label("int array"))
            .map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }))
        .parse_next(input),
        TagType::LongArray => (arrays::long_array_parser(options, None)
            .context(StrContext::Label("long array"))
            .map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }))
        .parse_next(input),
        TagType::End => fail.parse_next(input),
    })
}

/// Parses a root NBT tag.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::root_tag_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = root_tag_parser(NbtDecodeOptions::JAVA_1_21_5);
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
/// let CowTag::Owned(OwnedTag::Compound(result)) = result else {
///     unreachable!();
/// };
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
/// ```
#[must_use]
pub fn root_tag_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], (Cow<'s, SmallJavaStr>, CowTag<'s>), ContextError> {
    trace("root tag", move |input: &mut &'s [u8]| {
        let tag_type = any
            .try_map(|b| TagType::try_from_options(b, options))
            .parse_next(input)?;
        let key = string_parser(options).parse_next(input)?;
        let values = untagged_nbt_parser(options, tag_type).parse_next(input)?;

        Ok((key, values))
    })
}

/// Parses a root or unnamed NBT tag.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::any_tag_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = any_tag_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// // Root Compound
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
/// assert!(name.is_some_and(|name| name.is_empty()));
///
/// let CowTag::Owned(OwnedTag::Compound(result)) = result else {
///     unreachable!();
/// };
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
///
/// // Unnamed Compound
/// let (name, result) = parser.parse(&[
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
/// assert!(name.is_none());
///
/// let CowTag::Owned(OwnedTag::Compound(result)) = result else {
///     unreachable!();
/// };
///
/// let mut iter = result.into_iter();
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "byte");
/// assert!(v == OwnedTag::Byte(10_i8));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "int");
/// assert!(v == OwnedTag::Int(20_i32));
///
/// let (k, v) = iter.next().unwrap();
/// assert!(&*k == "bar");
/// assert!(v == BorrowedTag::ByteArray(&[1_i8, 2, 3, 4]));
/// ```
#[must_use]
pub fn any_tag_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], (Option<Cow<'s, SmallJavaStr>>, CowTag<'s>), ContextError> {
    trace("root tag", move |input: &mut &'s [u8]| {
        let tag_type = any
            .try_map(|b| TagType::try_from_options(b, options))
            .parse_next(input)?;
        let key = opt(string_parser(options)).parse_next(input)?;
        let values = untagged_nbt_parser(options, tag_type).parse_next(input)?;

        Ok((key, values))
    })
}

#[inline]
pub(crate) fn take_array<const N: usize>(input: &mut &[u8]) -> winnow::Result<[u8; N]> {
    trace("take array", take(N).try_map(<[u8; N]>::try_from)).parse_next(input)
}
