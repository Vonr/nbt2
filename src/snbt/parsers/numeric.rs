//! Parsers for SNBT numbers.

use std::{borrow::Cow, fmt::Display};

use winnow::{
    ascii::Caseless,
    combinator::*,
    error::{ContextError, FromExternalError, StrContext},
    prelude::*,
    stream::{AsChar, ContainsToken},
    token::*,
};

use crate::{
    numeric::{Float, Integral},
    snbt::SnbtDecodeOptions,
};

/// Parses an SNBT byte.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::byte_parser;
/// use ::nbt2::prelude::*;
/// use ::std::fmt::Write;
///
/// let mut parser = byte_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
/// assert_eq!(parser.parse("true"), Ok(1));
/// assert_eq!(parser.parse("fAlsE"), Ok(0));
/// assert!(parser.parse("B").is_err());
/// assert!(parser.parse("256b").is_err());
///
/// let mut s = String::new();
/// for (unsigned, signed) in (u8::MIN..u8::MAX).map(|n| (n, n.cast_signed())) {
///     let mut parser = byte_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///     s.clear();
///     write!(s, "{signed}b");
///     assert_eq!(parser.parse(&s), Ok(signed));
///     drop(parser);
///
///     let mut parser = byte_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///     s.clear();
///     write!(s, "{unsigned}ub");
///     assert_eq!(parser.parse(&s), Ok(signed));
/// }
/// ```
pub fn byte_parser<'s>(
    options: SnbtDecodeOptions,
    in_array: bool,
) -> impl Parser<&'s str, i8, ContextError> {
    move |input: &mut &'s str| {
        if opt(Caseless("true")).parse_next(input)?.is_some() {
            return Ok(1);
        } else if opt(Caseless("false")).parse_next(input)?.is_some() {
            return Ok(0);
        }

        let ParsedInnerInteger {
            digits,
            is_negative,
            is_unsigned,
            radix,
            ..
        } = integer_inner(options, Requirement::new(('b', 'B'), !in_array)).parse_next(input)?;

        if radix == 0 {
            return Ok(0);
        }

        if !is_unsigned && is_negative {
            u8::from_str_radix(&digits, radix)
                .map(|v| {
                    if v <= i8::MAX as u8 {
                        -(v as i8)
                    } else {
                        v as i8
                    }
                })
                .map_err(|e| ContextError::from_external_error(input, e))
        } else {
            if is_unsigned {
                u8::from_str_radix(&digits, radix).map(u8::cast_signed)
            } else {
                i8::from_str_radix(&digits, radix)
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        }
    }
}

/// Parses an SNBT short.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::short_parser;
/// use ::nbt2::prelude::*;
/// use ::std::fmt::Write;
///
/// let mut parser = short_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
/// assert!(parser.parse("S").is_err());
/// assert!(parser.parse("655536s").is_err());
///
/// let mut s = String::new();
/// for (unsigned, signed) in (u16::MIN..u16::MAX).map(|n| (n, n.cast_signed())) {
///     let mut parser = short_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///     s.clear();
///     write!(s, "{signed}s");
///     assert_eq!(parser.parse(&s), Ok(signed));
///     drop(parser);
///
///     let mut parser = short_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///     s.clear();
///     write!(s, "{unsigned}us");
///     assert_eq!(parser.parse(&s), Ok(signed));
/// }
/// ```
pub fn short_parser<'s>(
    options: SnbtDecodeOptions,
    in_array: bool,
) -> impl Parser<&'s str, i16, ContextError> {
    move |input: &mut &'s str| {
        let ParsedInnerInteger {
            digits,
            is_negative,
            is_unsigned,
            radix,
            ..
        } = match (in_array, options.narrow_array_elements) {
            (true, true) => integer_inner(options, Requirement::Optional(('s', 'S', 'b', 'B')))
                .parse_next(input)?,
            (true, false) => {
                integer_inner(options, Requirement::Optional(('s', 'S'))).parse_next(input)?
            }
            (false, _) => {
                integer_inner(options, Requirement::Required(('s', 'S'))).parse_next(input)?
            }
        };

        if radix == 0 {
            return Ok(0);
        }

        if !is_unsigned && is_negative {
            u16::from_str_radix(&digits, radix)
                .map(|v| {
                    if v <= i16::MAX as u16 {
                        -(v as i16)
                    } else {
                        v as i16
                    }
                })
                .map_err(|e| ContextError::from_external_error(input, e))
        } else {
            if is_unsigned {
                u16::from_str_radix(&digits, radix).map(u16::cast_signed)
            } else {
                i16::from_str_radix(&digits, radix)
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        }
    }
}

/// Parses an SNBT int.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::int_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = int_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///
/// assert_eq!(parser.parse("10"), Ok(10));
/// assert_eq!(parser.parse("-2_147_483_648"), Ok(-2147483648));
/// assert_eq!(parser.parse("4294967295ui"), Ok(-1));
///
/// assert!(parser.parse("").is_err());
/// assert!(parser.parse("4294967296").is_err());
/// ```
pub fn int_parser<'s>(
    options: SnbtDecodeOptions,
    in_array: bool,
) -> impl Parser<&'s str, i32, ContextError> {
    move |input: &mut &'s str| {
        let ParsedInnerInteger {
            digits,
            is_negative,
            is_unsigned,
            radix,
            ..
        } = match (in_array, options.narrow_array_elements) {
            (true, true) => integer_inner(
                options,
                Requirement::Optional(('i', 'I', 's', 'S', 'b', 'B')),
            )
            .parse_next(input)?,
            _ => integer_inner(options, Requirement::Optional(('i', 'I'))).parse_next(input)?,
        };

        if radix == 0 {
            return Ok(0);
        }

        if !is_unsigned && is_negative {
            u32::from_str_radix(&digits, radix)
                .map(|v| {
                    if v <= i32::MAX as u32 {
                        -(v as i32)
                    } else {
                        v as i32
                    }
                })
                .map_err(|e| ContextError::from_external_error(input, e))
        } else {
            if is_unsigned {
                u32::from_str_radix(&digits, radix).map(u32::cast_signed)
            } else {
                i32::from_str_radix(&digits, radix)
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        }
    }
}

/// Parses an SNBT long.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::long_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = long_parser(SnbtDecodeOptions::JAVA_1_21_5, false);
///
/// assert_eq!(parser.parse("10L"), Ok(10));
/// assert_eq!(parser.parse("-9223372036854775808l"), Ok(-9223372036854775808));
/// assert_eq!(parser.parse("18_446_744_073_709_551_615uL"), Ok(-1));
/// assert_eq!(parser.parse("-1L"), Ok(-1));
/// assert_eq!(parser.parse("9223372036854775807l"), Ok(9223372036854775807));
///
/// assert!(parser.parse("L").is_err());
/// assert!(parser.parse("18446744073709551616l").is_err());
/// ```
pub fn long_parser<'s>(
    options: SnbtDecodeOptions,
    in_array: bool,
) -> impl Parser<&'s str, i64, ContextError> {
    move |input: &mut &'s str| {
        let ParsedInnerInteger {
            digits,
            is_negative,
            is_unsigned,
            radix,
            ..
        } = match (in_array, options.narrow_array_elements) {
            (true, true) => integer_inner(
                options,
                Requirement::Optional(('l', 'L', 'i', 'I', 's', 'S', 'b', 'B')),
            )
            .parse_next(input)?,
            (true, false) => {
                integer_inner(options, Requirement::Optional(('l', 'L'))).parse_next(input)?
            }
            (false, _) => {
                integer_inner(options, Requirement::Required(('l', 'L'))).parse_next(input)?
            }
        };

        if radix == 0 {
            return Ok(0);
        }

        if !is_unsigned && is_negative {
            u64::from_str_radix(&digits, radix)
                .map(|v| {
                    if v <= i64::MAX as u64 {
                        -(v as i64)
                    } else {
                        v as i64
                    }
                })
                .map_err(|e| ContextError::from_external_error(input, e))
        } else {
            if is_unsigned {
                u64::from_str_radix(&digits, radix).map(u64::cast_signed)
            } else {
                i64::from_str_radix(&digits, radix)
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        }
    }
}

/// Parses an SNBT byte, short, int, or long.
///
/// This is faster than checking all [`byte_parser`], [`short_parser`], [`int_parser`],
/// and [`long_parser`].
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::integral_parser;
/// use ::nbt2::prelude::*;
/// use ::std::fmt::Write;
///
/// let mut s = String::new();
/// for i in i8::MIN..=i8::MAX {
///     let mut parser = integral_parser(SnbtDecodeOptions::JAVA_1_21_5);
///     s.clear();
///     write!(s, "{i}");
///     let suffix = i.rem_euclid(4) as usize;
///     if suffix != 3 {
///         s.push(['b', 's', 'l'][suffix]);
///     }
///
///     assert_eq!(parser.parse(&s).map(i64::from), Ok(i.into()));
/// }
/// ```
pub fn integral_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Integral, ContextError> {
    move |input: &mut &'s str| {
        if opt(Caseless("true")).parse_next(input)?.is_some() {
            return Ok(Integral::Byte(1));
        } else if opt(Caseless("false")).parse_next(input)?.is_some() {
            return Ok(Integral::Byte(0));
        }

        let ParsedInnerInteger {
            radix,
            is_negative,
            digits,
            is_unsigned,
            type_suffix,
        } = integer_inner(
            options,
            Requirement::Optional(('b', 'B', 's', 'S', 'i', 'I', 'l', 'L')),
        )
        .parse_next(input)?;

        if radix == 0 {
            return Ok(Integral::Byte(0));
        }

        let digits = &digits;

        if !is_unsigned && is_negative {
            match type_suffix.unwrap_or_default() {
                TypeSuffix::Byte => u8::from_str_radix(digits, radix)
                    .map(|v| {
                        if v <= i8::MAX as u8 {
                            -(v as i8)
                        } else {
                            v as i8
                        }
                    })
                    .map(Integral::Byte),
                TypeSuffix::Short => u16::from_str_radix(digits, radix)
                    .map(|v| {
                        if v <= i16::MAX as u16 {
                            -(v as i16)
                        } else {
                            v as i16
                        }
                    })
                    .map(Integral::Short),
                TypeSuffix::Int => u32::from_str_radix(digits, radix)
                    .map(|v| {
                        if v <= i32::MAX as u32 {
                            -(v as i32)
                        } else {
                            v as i32
                        }
                    })
                    .map(Integral::Int),
                TypeSuffix::Long => u64::from_str_radix(digits, radix)
                    .map(|v| {
                        if v <= i64::MAX as u64 {
                            -(v as i64)
                        } else {
                            v as i64
                        }
                    })
                    .map(Integral::Long),
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        } else {
            if is_unsigned {
                match type_suffix.unwrap_or_default() {
                    TypeSuffix::Byte => u8::from_str_radix(digits, radix)
                        .map(u8::cast_signed)
                        .map(Integral::Byte),
                    TypeSuffix::Short => u16::from_str_radix(digits, radix)
                        .map(u16::cast_signed)
                        .map(Integral::Short),
                    TypeSuffix::Int => u32::from_str_radix(digits, radix)
                        .map(u32::cast_signed)
                        .map(Integral::Int),
                    TypeSuffix::Long => u64::from_str_radix(digits, radix)
                        .map(u64::cast_signed)
                        .map(Integral::Long),
                }
            } else {
                match type_suffix.unwrap_or_default() {
                    TypeSuffix::Byte => i8::from_str_radix(digits, radix).map(Integral::Byte),
                    TypeSuffix::Short => i16::from_str_radix(digits, radix).map(Integral::Short),
                    TypeSuffix::Int => i32::from_str_radix(digits, radix).map(Integral::Int),
                    TypeSuffix::Long => i64::from_str_radix(digits, radix).map(Integral::Long),
                }
            }
            .map_err(|e| ContextError::from_external_error(input, e))
        }
    }
}

pub(crate) fn integer_inner<'s>(
    options: SnbtDecodeOptions,
    type_suffix_parser: Requirement<impl ContainsToken<char> + Copy>,
) -> impl Parser<&'s str, ParsedInnerInteger<'s>, ContextError> {
    trace("integer_inner", move |input: &mut &'s str| {
        let sign = opt(alt(('-', '+'))).parse_next(input)?;

        let radix_char = match options.integral_radixes {
            true => opt(('0', one_of(('x', 'X', 'b', 'B'))).map(|(_, v)| v)).parse_next(input)?,
            false => None,
        };

        let radix = match radix_char {
            Some('b' | 'B') => 2,
            Some('x' | 'X') => 16,
            _ => 10,
        };

        let initial = *input;

        let underscore = |b| options.freeform_numerals && b == '_';

        let numbers = match radix {
            16 => take_while(.., |c| AsChar::is_hex_digit(c) || underscore(c))
                .verify(digits_are_valid)
                .parse_next(input)?,
            10 => take_while(.., |c| AsChar::is_dec_digit(c) || underscore(c))
                .verify(digits_are_valid)
                .parse_next(input)?,
            2 => match options.freeform_numerals {
                true => take_while(.., ('0', '1', '_'))
                    .verify(digits_are_valid)
                    .parse_next(input)?,
                false => take_while(.., ('0', '1')).parse_next(input)?,
            },
            _ => unreachable!(),
        };

        let is_negative = matches!(sign, Some('-'));

        if !numbers.chars().any(AsChar::is_hex_digit) {
            if radix == 2 && type_suffix_parser.contains_token(radix_char.unwrap()) {
                return Ok(ParsedInnerInteger {
                    digits: "0".into(),
                    is_negative,
                    is_unsigned: false,
                    radix: 0,
                    type_suffix: None,
                });
            } else {
                let mut e = ContextError::from_input(input);
                e.push(StrContext::Expected("binary digits".into()));
                return Err(e);
            }
        }

        let digits_len = input.len();
        let digits = &initial[..initial.len() - digits_len];
        let digits: Cow<'_, str> = match options.freeform_numerals && digits.contains('_') {
            true => digits.replace('_', "").into(),
            false => digits.into(),
        };

        if input.peek_token() == Some('.') {
            let mut e = ContextError::from_input(input);
            e.push(StrContext::Expected("end of integer".into()));
            return Err(e);
        }

        let signedness_suffix = match options.signed_integrals {
            true => opt(one_of(('u', 'U', 's', 'S'))).parse_next(input)?,
            false => None,
        };

        let mut is_unsigned = match signedness_suffix {
            Some('u' | 'U') => true,
            None if radix != 10 => true,
            _ => false,
        };

        not(one_of(('f', 'F', 'd', 'D'))).parse_next(input)?;

        let type_suffix = match type_suffix_parser {
            Requirement::Required(set) => {
                match one_of::<&str, _, ContextError>(set)
                    .try_map(TypeSuffix::try_from)
                    .parse_next(input)
                {
                    Ok(suffix) => Some(suffix),
                    Err(_)
                        if let Some(signedness_suffix) = signedness_suffix
                            && set.contains_token(signedness_suffix)
                            && matches!(signedness_suffix, 's' | 'S') =>
                    {
                        Some(TypeSuffix::Short)
                    }
                    _ => {
                        let mut e = ContextError::from_input(input);
                        e.push(StrContext::Expected(
                            "type suffix after signedness suffix".into(),
                        ));
                        return Err(e);
                    }
                }
            }
            Requirement::Optional(set) => {
                let mut type_suffix =
                    opt(one_of::<&str, _, ContextError>(set).try_map(TypeSuffix::try_from))
                        .parse_next(input)?;

                if let Some(signedness_suffix) = signedness_suffix
                    && type_suffix.is_none()
                {
                    if set.contains_token(signedness_suffix)
                        && matches!(signedness_suffix, 's' | 'S')
                    {
                        type_suffix = Some(TypeSuffix::Short);
                        // signedness_suffix = None;
                        is_unsigned = radix != 10;
                    } else {
                        fail.context(StrContext::Expected(
                            "type suffix after signedness suffix".into(),
                        ))
                        .parse_next(input)?;
                    }
                }

                type_suffix
            }
        };

        Ok(ParsedInnerInteger {
            radix,
            is_negative,
            digits,
            is_unsigned,
            type_suffix,
        })
    })
}

/// Parses an SNBT double.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::double_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = double_parser(SnbtDecodeOptions::JAVA_1_21_5);
/// assert_eq!(parser.parse("1"), Ok(1_f64));
/// assert_eq!(parser.parse("2d"), Ok(2_f64));
/// assert_eq!(parser.parse(".3d"), Ok(0.3_f64));
/// assert_eq!(parser.parse("4.d"), Ok(4.0_f64));
/// assert_eq!(parser.parse(".5E1d"), Ok(5.0_f64));
/// assert_eq!(parser.parse("6_0E-1d"), Ok(6.0_f64));
/// ```
pub fn double_parser<'s>(options: SnbtDecodeOptions) -> impl Parser<&'s str, f64, ContextError> {
    move |input: &mut &'s str| {
        let initial = *input;

        let digitn = |options: SnbtDecodeOptions, n| {
            move |input: &mut &'s str| match options.freeform_numerals {
                true => {
                    take_while::<_, _, ContextError>(n.., |c| AsChar::is_dec_digit(c) || c == '_')
                        .verify(digits_are_valid)
                        .parse_next(input)
                }
                false => {
                    take_while::<_, _, ContextError>(n.., AsChar::is_dec_digit).parse_next(input)
                }
            }
        };

        let mut digit0 = digitn(options, 0);
        let mut digit1 = digitn(options, 1);

        if options.freeform_numerals {
            let before = digit0.parse_next(input)?;
            if before.is_empty() {
                ('.', digit1).parse_next(input)?;
            } else {
                opt(('.', digit0)).parse_next(input)?;
            }
        } else {
            digit1.parse_next(input)?;
            opt(('.', digit1)).parse_next(input)?;
        }

        if options.freeform_numerals {
            opt((one_of(('e', 'E')), opt(alt(('-', '+'))), digit1)).parse_next(input)?;
        }

        let slice = &initial[..initial.len() - input.len()];
        let slice = match options.freeform_numerals && slice.contains('_') {
            true => &slice.replace('_', ""),
            false => slice,
        };

        match input.peek_token() {
            Some('d' | 'D') => {
                *input = &input[1..];
            }
            Some('b' | 'B' | 's' | 'S' | 'i' | 'I' | 'l' | 'L') => {
                fail.parse_next(input)?;
            }
            _ => {}
        }

        fast_float2::parse(slice).map_err(|e| ContextError::from_external_error(input, e))
    }
}

/// Parses an SNBT float.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::float_parser;
/// use ::nbt2::prelude::*;
///
/// let mut parser = float_parser(SnbtDecodeOptions::JAVA_1_21_5);
/// assert_eq!(parser.parse("1f"), Ok(1_f32));
/// assert_eq!(parser.parse("2f"), Ok(2_f32));
/// assert_eq!(parser.parse(".3f"), Ok(0.3_f32));
/// assert_eq!(parser.parse("4.f"), Ok(4.0_f32));
/// assert_eq!(parser.parse(".5E1f"), Ok(5.0_f32));
/// assert_eq!(parser.parse("6_0E-1f"), Ok(6.0_f32));
/// ```
pub fn float_parser<'s>(options: SnbtDecodeOptions) -> impl Parser<&'s str, f32, ContextError> {
    move |input: &mut &'s str| {
        let initial = *input;

        let digitn = |options: SnbtDecodeOptions, n| {
            move |input: &mut &'s str| match options.freeform_numerals {
                true => {
                    take_while::<_, _, ContextError>(n.., |c| AsChar::is_dec_digit(c) || c == '_')
                        .verify(digits_are_valid)
                        .parse_next(input)
                }
                false => {
                    take_while::<_, _, ContextError>(n.., AsChar::is_dec_digit).parse_next(input)
                }
            }
        };

        let mut digit0 = digitn(options, 0);
        let mut digit1 = digitn(options, 1);

        if options.freeform_numerals {
            let before = digit0.parse_next(input)?;
            if before.is_empty() {
                ('.', digit1).parse_next(input)?;
            } else {
                opt(('.', digit0)).parse_next(input)?;
            }
        } else {
            digit1.parse_next(input)?;
            opt(('.', digit1)).parse_next(input)?;
        }

        if options.freeform_numerals {
            opt((one_of(('e', 'E')), opt(alt(('-', '+'))), digit1)).parse_next(input)?;
        }

        let slice = &initial[..initial.len() - input.len()];
        let slice = match options.freeform_numerals && slice.contains('_') {
            true => &slice.replace('_', ""),
            false => slice,
        };

        one_of(('f', 'F')).parse_next(input)?;

        fast_float2::parse(slice).map_err(|e| ContextError::from_external_error(input, e))
    }
}

/// Parses an SNBT float or double.
///
/// This is faster than checking both `float_parser` and `double_parser`.
///
/// # Examples
///
/// ```
/// # use ::nbt2::snbt::parsers::floating_parser;
/// use ::nbt2::prelude::*;
/// use ::nbt2::numeric::Float;
///
/// let mut parser = floating_parser(SnbtDecodeOptions::JAVA_1_21_5);
/// assert_eq!(parser.parse("1f"), Ok(Float::Single(1_f32)));
/// assert_eq!(parser.parse("2d"), Ok(Float::Double(2_f64)));
/// assert_eq!(parser.parse(".3f"), Ok(Float::Single(0.3_f32)));
/// assert_eq!(parser.parse("4.d"), Ok(Float::Double(4.0_f64)));
/// assert_eq!(parser.parse(".5E1f"), Ok(Float::Single(5.0_f32)));
/// assert_eq!(parser.parse("6_0E-1"), Ok(Float::Double(6.0_f64)));
/// ```
pub fn floating_parser<'s>(
    options: SnbtDecodeOptions,
) -> impl Parser<&'s str, Float, ContextError> {
    trace("floating_parser", move |input: &mut &'s str| {
        let initial = *input;

        fn digitn<'s, const N: usize>(
            options: SnbtDecodeOptions,
        ) -> impl Parser<&'s str, &'s str, ContextError> + Copy {
            move |input: &mut &'s str| match options.freeform_numerals {
                true => {
                    take_while::<_, _, ContextError>(N.., |c| AsChar::is_dec_digit(c) || c == '_')
                        .verify(digits_are_valid)
                        .parse_next(input)
                }
                false => {
                    take_while::<_, _, ContextError>(N.., AsChar::is_dec_digit).parse_next(input)
                }
            }
        }

        let digit0 = || trace("digit0", digitn::<0>(options));
        let digit1 = || trace("digit1", digitn::<1>(options));

        opt(alt(('-', '+'))).parse_next(input)?;

        if options.freeform_numerals {
            let before = trace("digit0", digit0()).parse_next(input)?;
            if before.is_empty() {
                ('.', digit1()).parse_next(input)?;
            } else {
                opt(('.', digit0())).parse_next(input)?;
            }
        } else {
            digit1().parse_next(input)?;
            opt(('.', digit1())).parse_next(input)?;
        }

        if options.freeform_numerals {
            opt((one_of(('e', 'E')), opt(alt(('-', '+'))), digit1())).parse_next(input)?;
        }

        let slice = &initial[..initial.len() - input.len()];
        let slice = match options.freeform_numerals && slice.contains('_') {
            true => &slice.replace('_', ""),
            false => slice,
        };

        match input.peek_token() {
            Some('b' | 'B' | 's' | 'S' | 'i' | 'I' | 'l' | 'L') => fail.parse_next(input)?,
            Some('d' | 'D') => match fast_float2::parse(slice) {
                Ok(v) => {
                    *input = &input[1..];
                    Ok(Float::Double(v))
                }
                Err(e) => Err(ContextError::from_external_error(input, e)),
            },
            Some('f' | 'F') => match fast_float2::parse(slice) {
                Ok(v) => {
                    *input = &input[1..];
                    Ok(Float::Single(v))
                }
                Err(e) => Err(ContextError::from_external_error(input, e)),
            },
            _ => match fast_float2::parse(slice) {
                Ok(v) => Ok(Float::Double(v)),
                Err(e) => Err(ContextError::from_external_error(input, e)),
            },
        }
    })
}

pub(crate) struct ParsedInnerInteger<'input> {
    pub radix: u32,
    pub is_negative: bool,
    pub digits: Cow<'input, str>,
    pub is_unsigned: bool,
    pub type_suffix: Option<TypeSuffix>,
}

pub(crate) enum Requirement<T> {
    Required(T),
    Optional(T),
}

impl<T> Requirement<T> {
    pub fn new(value: T, required: bool) -> Self {
        (match required {
            true => Self::Required,
            false => Self::Optional,
        })(value)
    }
}

impl<T, V: ContainsToken<T>> ContainsToken<T> for Requirement<V> {
    fn contains_token(&self, token: T) -> bool {
        match self {
            Requirement::Required(v) => v.contains_token(token),
            Requirement::Optional(v) => v.contains_token(token),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TypeSuffix {
    Byte,
    Short,
    #[default]
    Int,
    Long,
}

/// The error type for attempting to convert a [`char`] to a non-existent or invalid [`TypeSuffix`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct InvalidTypeSuffixError(pub char);

impl Display for InvalidTypeSuffixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid tag: {}", self.0)
    }
}

impl std::error::Error for InvalidTypeSuffixError {}

impl TryFrom<char> for TypeSuffix {
    type Error = InvalidTypeSuffixError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'b' | 'B' => Ok(Self::Byte),
            's' | 'S' => Ok(Self::Short),
            'i' | 'I' => Ok(Self::Int),
            'l' | 'L' => Ok(Self::Long),
            _ => Err(InvalidTypeSuffixError(value)),
        }
    }
}

fn digits_are_valid(s: &str) -> bool {
    if s.starts_with('_') || s.ends_with('_') {
        return false;
    }

    s.as_bytes()
        .array_windows::<2>()
        .all(|s| s[0] != b'_' || s[1].is_ascii_hexdigit())
}
