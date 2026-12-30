//! Parsers for NBT.

use std::borrow::Cow;

use winnow::{
    combinator::{dispatch, fail, trace},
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
    move |input: &mut &'s [u8]| {
        dispatch! { any.try_map(TagType::try_from);
            TagType::Byte => numeric::byte_parser(options).context(StrContext::Label("byte")).map(OwnedTag::Byte).map(CowTag::Owned),
            TagType::Short => numeric::short_parser(options).context(StrContext::Label("short")).map(OwnedTag::Short).map(CowTag::Owned),
            TagType::Int => numeric::int_parser(options).context(StrContext::Label("int")).map(OwnedTag::Int).map(CowTag::Owned),
            TagType::Long => numeric::long_parser(options).context(StrContext::Label("long")).map(OwnedTag::Long).map(CowTag::Owned),
            TagType::Float => numeric::float_parser(options).context(StrContext::Label("float")).map(OwnedTag::Float).map(CowTag::Owned),
            TagType::Double => numeric::double_parser(options).context(StrContext::Label("double")).map(OwnedTag::Double).map(CowTag::Owned),
            TagType::ByteArray => arrays::byte_array_parser(options, None)
                .context(StrContext::Label("byte array"))
                .map(|a| match a {
                    Cow::Owned(v) => CowTag::Owned(v.into()),
                    Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                }),
            TagType::String => string::string_parser(options)
                .context(StrContext::Label("string"))
                .map(|a| match a {
                    Cow::Owned(v) => CowTag::Owned(v.into()),
                    Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                }),
            TagType::List => list::list_parser(options)
                .context(StrContext::Label("list"))
                .map(CowTag::from),
            TagType::Compound => compound::compound_parser(options)
                .context(StrContext::Label("compound"))
                .map(|v| CowTag::Owned(v.into_iter().map(|(k, v)| (k.into_owned(), v.into_owned())).collect())),
            TagType::IntArray => arrays::int_array_parser(options, None)
                .context(StrContext::Label("int array"))
                .map(|a| match a {
                    Cow::Owned(v) => CowTag::Owned(v.into()),
                    Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                }),
            TagType::LongArray => arrays::long_array_parser(options, None)
                .context(StrContext::Label("long array"))
                .map(|a| match a {
                    Cow::Owned(v) => CowTag::Owned(v.into()),
                    Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
                }),
            _ => fail,
        }
        .parse_next(input)
    }
}

#[inline]
pub(crate) fn take_array<const N: usize>(input: &mut &[u8]) -> winnow::Result<[u8; N]> {
    trace("take array", take(N).try_map(<[u8; N]>::try_from)).parse_next(input)
}
