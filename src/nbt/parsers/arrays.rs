//! Parsers for NBT arrays.

use std::borrow::Cow;

use winnow::{
    combinator::trace,
    error::{ContextError, StrContext},
    prelude::*,
    token::take,
};

use crate::nbt::{NbtDecodeOptions, parsers::numeric::int_parser};

/// Parses an NBT byte array.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::byte_array_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = byte_array_parser(NbtDecodeOptions::JAVA_1_21_5, None);
///
/// assert_eq!(
///     parser.parse(&[
///         0, 0, 0, 3, // Length, signed, big-endian
///         10, // Element 1
///         20, // Element 2
///         30, // Element 3
///     ]),
///     Ok((&[10, 20, 30]).into())
/// );
/// ```
pub fn byte_array_parser<'s>(
    options: NbtDecodeOptions,
    len: Option<usize>,
) -> impl Parser<&'s [u8], Cow<'s, [i8]>, ContextError> {
    trace("byte array", move |input: &mut &'s [u8]| {
        let len = len.map(Ok).unwrap_or_else(|| {
            int_parser(options)
                .try_map(usize::try_from)
                .parse_next(input)
        })?;
        let elems = take(len).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.iter().map(|&n| i8::from_le_bytes([n])).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.iter().map(|&n| i8::from_be_bytes([n])).collect(),
            },
        })
    })
}

pub(crate) fn short_array_parser<'s>(
    options: NbtDecodeOptions,
    len: usize,
) -> impl Parser<&'s [u8], Cow<'s, [i16]>, ContextError> {
    trace("short array", move |input: &mut &'s [u8]| {
        let elems = take(len * std::mem::size_of::<i16>()).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.as_chunks().0.iter().map(|&a| i16::from_le_bytes(a)).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.as_chunks().0.iter().map(|&a| i16::from_be_bytes(a)).collect(),
            },
        })
    })
}

/// Parses an NBT int array.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::int_array_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = int_array_parser(NbtDecodeOptions::JAVA_1_21_5, None);
///
/// assert_eq!(
///     parser.parse(&[
///         0, 0, 0, 3, // Length, signed, big-endian
///         0, 0, 0, 10, // Element 1, big endian
///         0, 0, 0, 20, // Element 2, big endian
///         0, 0, 0, 30, // Element 3, big endian
///     ]),
///     Ok((&[10, 20, 30]).into())
/// );
/// ```
pub fn int_array_parser<'s>(
    options: NbtDecodeOptions,
    len: Option<usize>,
) -> impl Parser<&'s [u8], Cow<'s, [i32]>, ContextError> {
    trace("int array", move |input: &mut &'s [u8]| {
        if len.is_none() && !options.int_arrays {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Label(
                "type (support for int arrays not enabled)",
            ));
            return Err(e);
        }

        let len = len.map(Ok).unwrap_or_else(|| {
            int_parser(options)
                .try_map(usize::try_from)
                .parse_next(input)
        })?;
        let elems = take(len * std::mem::size_of::<i32>()).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.as_chunks().0.iter().map(|&a| i32::from_le_bytes(a)).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.as_chunks().0.iter().map(|&a| i32::from_be_bytes(a)).collect(),
            },
        })
    })
}

/// Parses an NBT long array.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::long_array_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = long_array_parser(NbtDecodeOptions::JAVA_1_21_5, None);
///
/// assert_eq!(
///     parser.parse(&[
///         0, 0, 0, 3, // Length, signed, big-endian
///         0, 0, 0, 0, 0, 0, 0, 10, // Element 1, big endian
///         0, 0, 0, 0, 0, 0, 0, 20, // Element 2, big endian
///         0, 0, 0, 0, 0, 0, 0, 30, // Element 3, big endian
///     ]),
///     Ok((&[10, 20, 30]).into())
/// );
/// ```
pub fn long_array_parser<'s>(
    options: NbtDecodeOptions,
    len: Option<usize>,
) -> impl Parser<&'s [u8], Cow<'s, [i64]>, ContextError> {
    trace("long array", move |input: &mut &'s [u8]| {
        if len.is_none() && !options.long_arrays {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Label(
                "type (support for long arrays not enabled)",
            ));
            return Err(e);
        }

        let len = len.map(Ok).unwrap_or_else(|| {
            int_parser(options)
                .try_map(usize::try_from)
                .parse_next(input)
        })?;
        let elems = take(len * std::mem::size_of::<i64>()).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.as_chunks().0.iter().map(|&a| i64::from_le_bytes(a)).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.as_chunks().0.iter().map(|&a| i64::from_be_bytes(a)).collect(),
            },
        })
    })
}

pub(crate) fn float_array_parser<'s>(
    options: NbtDecodeOptions,
    len: usize,
) -> impl Parser<&'s [u8], Cow<'s, [f32]>, ContextError> {
    trace("float array", move |input: &mut &'s [u8]| {
        let elems = take(len * std::mem::size_of::<f32>()).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.as_chunks().0.iter().map(|&a| f32::from_le_bytes(a)).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.as_chunks().0.iter().map(|&a| f32::from_be_bytes(a)).collect(),
            },
        })
    })
}

pub(crate) fn double_array_parser<'s>(
    options: NbtDecodeOptions,
    len: usize,
) -> impl Parser<&'s [u8], Cow<'s, [f64]>, ContextError> {
    trace("double array", move |input: &mut &'s [u8]| {
        let elems = take(len * std::mem::size_of::<f64>()).parse_next(input)?;

        Ok(cfg_select! {
            target_endian = "big" => match options.little_endian {
                true => elems.as_chunks().0.iter().map(|&a| f64::from_le_bytes(a)).collect(),
                false => bytemuck::cast_slice(elems).into(),
            },
            target_endian = "little" => match options.little_endian {
                true => bytemuck::cast_slice(elems).into(),
                false => elems.as_chunks().0.iter().map(|&a| f64::from_be_bytes(a)).collect(),
            },
        })
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_array_test() {
        use crate::NbtDecodeOptions;
        use crate::nbt::parsers::short_array_parser;
        use crate::winnow::Parser;

        let mut parser = short_array_parser(NbtDecodeOptions::JAVA_1_21_5, 3);

        assert_eq!(
            parser.parse(&[
                0, 10, // Element 1, big endian
                0, 20, // Element 2, big endian
                0, 30, // Element 3, big endian
            ]),
            Ok((&[10, 20, 30]).into())
        );
    }
}
