//! Parsers for NBT strings.

use std::borrow::Cow;

use nbt2_java_string::SmallJavaStr;
use winnow::{
    combinator::trace,
    error::{ContextError, FromExternalError},
    prelude::*,
    token::take,
};

use crate::nbt::{NbtDecodeOptions, parsers::numeric::short_parser};

/// Parses an NBT string.
///
/// # Examples
///
/// ```
/// # use ::nbt2::nbt::parsers::string_parser;
/// # use ::std::borrow::Cow;
/// use ::nbt2::prelude::*;
///
/// let mut parser = string_parser(NbtDecodeOptions::JAVA_1_21_5);
///
/// assert_eq!(
///     parser.parse(&[
///         0, 5,
///         b'H', b'e', b'l', b'l', b'o'
///     ]),
///     Ok(Cow::Borrowed("Hello".into()))
/// );
/// ```
#[must_use]
pub fn string_parser<'s>(
    options: NbtDecodeOptions,
) -> impl Parser<&'s [u8], Cow<'s, SmallJavaStr>, ContextError> {
    trace("string", move |input: &mut &'s [u8]| {
        let len = short_parser(options)
            .try_map(usize::try_from)
            .parse_next(input)?;
        let elems = take(len).parse_next(input)?;

        SmallJavaStr::from_modified_utf8(elems)
            .map_err(|e| ContextError::from_external_error(input, e))
    })
}
