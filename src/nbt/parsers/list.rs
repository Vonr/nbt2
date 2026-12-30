//! Parsers for NBT lists.

use std::borrow::Cow;

use nbt2_java_string::JavaStr;
use winnow::{
    combinator::{fail, trace},
    error::ContextError,
    prelude::*,
    token::any,
};

use crate::{
    CowTag, TagType,
    list::CowList,
    nbt::{
        NbtDecodeOptions,
        parsers::{
            arrays::{
                byte_array_parser, double_array_parser, float_array_parser, int_array_parser,
                long_array_parser, short_array_parser,
            },
            compound::compound_parser,
            numeric::int_parser,
            string::string_parser,
        },
    },
};

/// Parses an NBT list.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::list_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = list_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// let result = parser.parse(&[
///     TagType::Short as u8, // Element type
///     0, 0, 0, 3, // Length, signed, big endian,
///     0, 10, // Element 1
///     0, 20, // Element 1
///     0, 30, // Element 1
/// ]).unwrap();
///
/// let CowList::Short(list) = result else {
///     panic!();
/// };
///
/// let mut iter = list.iter().copied();
/// assert_eq!(iter.next(), Some(10));
/// assert_eq!(iter.next(), Some(20));
/// assert_eq!(iter.next(), Some(30));
/// assert_eq!(iter.next(), None);
#[must_use]
pub fn list_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], CowList<'s>, ContextError> {
    trace("list", move |input: &mut &'s [u8]| {
        let tag = any.try_map(TagType::try_from).parse_next(input)?;
        let len = int_parser(options).parse_next(input)?;

        if len <= 0 {
            return Ok(match tag {
                TagType::End => CowList::End((&[]).into()),
                TagType::Byte => CowList::Byte((&[]).into()),
                TagType::Short => CowList::Short((&[]).into()),
                TagType::Int => CowList::Int((&[]).into()),
                TagType::Long => CowList::Long((&[]).into()),
                TagType::Float => CowList::Float((&[]).into()),
                TagType::Double => CowList::Double((&[]).into()),
                TagType::ByteArray => CowList::ByteArray((&[]).into()),
                TagType::String => CowList::String((&[]).into()),
                TagType::List => CowList::List((&[]).into()),
                TagType::Compound => CowList::Compound((&[]).into()),
                TagType::IntArray => CowList::IntArray((&[]).into()),
                TagType::LongArray => CowList::LongArray((&[]).into()),
            });
        }

        #[allow(clippy::cast_sign_loss)]
        let len = len as usize;

        match tag {
            TagType::End => fail.parse_next(input),
            TagType::Byte => byte_array_parser(options, Some(len))
                .map(CowList::Byte)
                .parse_next(input),
            TagType::Short => short_array_parser(options, len)
                .map(CowList::Short)
                .parse_next(input),
            TagType::Int => int_array_parser(options, Some(len))
                .map(CowList::Int)
                .parse_next(input),
            TagType::Long => long_array_parser(options, Some(len))
                .map(CowList::Long)
                .parse_next(input),
            TagType::Float => float_array_parser(options, len)
                .map(CowList::Float)
                .parse_next(input),
            TagType::Double => double_array_parser(options, len)
                .map(CowList::Double)
                .parse_next(input),
            TagType::ByteArray => {
                let mut vec = Vec::with_capacity(len.min(options.preallocation_max));

                for _ in 0..len {
                    vec.push(byte_array_parser(options, None).parse_next(input)?);
                }

                Ok(CowList::ByteArray(vec.into()))
            }
            TagType::String => {
                let mut vec = Vec::with_capacity(len.min(
                    options.preallocation_max / std::mem::size_of::<Cow<'_, [Cow<'_, JavaStr>]>>(),
                ));

                for _ in 0..len {
                    vec.push(string_parser(options).parse_next(input)?);
                }

                Ok(CowList::String(vec.into()))
            }
            TagType::List => {
                let mut vec = Vec::with_capacity(
                    len.min(options.preallocation_max / std::mem::size_of::<CowList>()),
                );

                for _ in 0..len {
                    vec.push(list_parser(options).parse_next(input)?);
                }

                Ok(CowList::List(vec.into()))
            }
            TagType::Compound => {
                let mut vec = Vec::with_capacity(len.min(
                    options.preallocation_max
                        / std::mem::size_of::<Cow<'_, [Cow<'_, [(Cow<'_, JavaStr>, CowTag<'_>)]>]>>(
                        ),
                ));

                for _ in 0..len {
                    vec.push(compound_parser(options).parse_next(input)?.into());
                }

                Ok(CowList::Compound(vec.into()))
            }
            TagType::IntArray => {
                let mut vec = Vec::with_capacity(
                    len.min(options.preallocation_max / std::mem::size_of::<Cow<'_, [i32]>>()),
                );

                for _ in 0..len {
                    vec.push(int_array_parser(options, None).parse_next(input)?);
                }

                Ok(CowList::IntArray(vec.into()))
            }
            TagType::LongArray => {
                let mut vec = Vec::with_capacity(
                    len.min(options.preallocation_max / std::mem::size_of::<Cow<'_, [i64]>>()),
                );

                for _ in 0..len {
                    vec.push(long_array_parser(options, None).parse_next(input)?);
                }

                Ok(CowList::LongArray(vec.into()))
            }
        }
    })
}
