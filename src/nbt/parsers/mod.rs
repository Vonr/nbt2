//! Parsers for NBT.

use std::borrow::Cow;

use winnow::{combinator::*, error::ContextError, prelude::*, token::*};

use crate::{
    BorrowedList, BorrowedTag, CowList, OwnedList, OwnedTag, TagType, nbt::NbtDecodeOptions,
    tag::CowTag,
};

pub mod arrays;
pub mod compound;
pub mod list;
pub mod numeric;
pub mod string;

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
///     Ok(BorrowedTag::String("hello world").into())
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
pub fn nbt_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], CowTag<'s>, ContextError> {
    move |input: &mut &'s [u8]| {
        dispatch! {any.try_map(TagType::try_from);
            TagType::Byte => numeric::byte_parser(options).map(OwnedTag::Byte).map(CowTag::Owned),
            TagType::Short => numeric::short_parser(options).map(OwnedTag::Short).map(CowTag::Owned),
            TagType::Int => numeric::int_parser(options).map(OwnedTag::Int).map(CowTag::Owned),
            TagType::Long => numeric::long_parser(options).map(OwnedTag::Long).map(CowTag::Owned),
            TagType::Float => numeric::float_parser(options).map(OwnedTag::Float).map(CowTag::Owned),
            TagType::Double => numeric::double_parser(options).map(OwnedTag::Double).map(CowTag::Owned),
            TagType::ByteArray => arrays::byte_array_parser(options, None).map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }),
            TagType::String => string::string_parser(options).map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }),
            TagType::List => list::list_parser(options).map(|a| match a {
                CowList::End(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Byte(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Short(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Int(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Long(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Float(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Double(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::ByteArray(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::String(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::List(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::Compound(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::IntArray(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),
                CowList::LongArray(Cow::Borrowed(v)) => BorrowedTag::List(BorrowedList::from(v)).into(),

                CowList::End(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Byte(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Short(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Int(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Long(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Float(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::Double(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v)).into(),
                CowList::ByteArray(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v.into_iter().map(|e| e.to_vec()).collect::<Vec<_>>())).into(),
                CowList::String(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v.into_iter().map(|e| e.to_string()).collect::<Vec<_>>())).into(),
                CowList::List(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v.into_iter().map(|e| e.into_owned()).collect::<Vec<_>>())).into(),
                CowList::Compound(Cow::Owned(v)) => OwnedTag::List(OwnedList::Compound(v.into_iter().map(|e| e.into_owned().into_iter().map(|(k, v)| (k.into_owned(), v.into_owned())).collect()).collect::<Vec<_>>())).into(),
                CowList::IntArray(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v.into_iter().map(|e| e.to_vec()).collect::<Vec<_>>())).into(),
                CowList::LongArray(Cow::Owned(v)) => OwnedTag::List(OwnedList::from(v.into_iter().map(|e| e.to_vec()).collect::<Vec<_>>())).into(),
            }),
            TagType::Compound => compound::compound_parser(options, false)
                .map(|v| CowTag::Owned(OwnedTag::Compound(v.into_iter().map(|(k, v)| (k.into_owned(), v.into_owned())).collect()))),
            TagType::IntArray => arrays::int_array_parser(options, None).map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }),
            TagType::LongArray => arrays::long_array_parser(options, None).map(|a| match a {
                Cow::Owned(v) => CowTag::Owned(v.into()),
                Cow::Borrowed(v) => CowTag::Borrowed(v.into()),
            }),
            _ => fail,
        }
        .parse_next(input)
    }
}

pub(crate) fn bytes<const N: usize>(input: &mut &[u8]) -> winnow::Result<[u8; N]> {
    take(N).try_map(<[u8; N]>::try_from).parse_next(input)
}
