//! Encoding NBT tags into SNBT.

use std::fmt::{Display, Formatter, Write};

use nbt2_java_string::{JavaStr, SmallJavaStr};

use crate::{
    BorrowedTag, OwnedTag,
    list::{BorrowedList, CowList, OwnedList},
    numeric::{Float, Integral},
    snbt::{
        SnbtEncodeOptions,
        parsers::strings::{char_may_be_unquoted, char_may_start_unquoted},
    },
    tag::CowTag,
};

/// Wrapper of an NBT value and [`SnbtEncodeOptions`] that implements [`Display`]
///
/// Does not deduplicate compounds with duplicate keys, handle it before displaying if needed.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Clone)]
pub struct SnbtDisplayer<T> {
    /// Data to display as SNBT.
    pub data: T,
    /// Options for displaying the data.
    pub options: SnbtEncodeOptions,
}

/// Implemented for NBT tags and lists.
pub trait SnbtDisplayable: Sized {
    /// Type of [`SnbtDisplayer::data`] being created.
    type Data;

    /// Wraps the tag into a [`SnbtDisplayer`] with the given options.
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data>;
}

trait WriteExt: Sized {
    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result;

    fn write_comma(self) -> std::fmt::Result;

    fn write_iter<E: Display>(self, value: impl IntoIterator<Item = E>) -> std::fmt::Result;

    fn write_compound<'a, K, V, I>(
        self,
        value: I,
        options: SnbtEncodeOptions,
        in_list: bool,
    ) -> std::fmt::Result
    where
        K: AsRef<SmallJavaStr> + 'a,
        &'a V: SnbtDisplayable + 'a,
        I: IntoIterator<Item = &'a (K, V)>,
        I::IntoIter: ExactSizeIterator,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Data>: std::fmt::Display;

    fn write_snbt_str(self, options: SnbtEncodeOptions, s: &JavaStr)
    -> Result<(), std::fmt::Error>;
}

impl WriteExt for &mut Formatter<'_> {
    #[inline]
    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result {
        self.write_str(match self.alternate() {
            true => alt,
            false => def,
        })
    }

    #[inline]
    fn write_comma(self) -> std::fmt::Result {
        match self.alternate() {
            true => self.write_str(", "),
            false => self.write_char(','),
        }
    }

    #[inline]
    fn write_iter<E: Display>(self, value: impl IntoIterator<Item = E>) -> std::fmt::Result {
        let mut iter = value.into_iter();
        if let Some(first) = iter.next() {
            first.fmt(self)?;
            for e in iter {
                self.write_comma()?;
                e.fmt(self)?;
            }
        }

        Ok(())
    }

    fn write_compound<'a, K, V, I>(
        self,
        value: I,
        options: SnbtEncodeOptions,
        in_list: bool,
    ) -> std::fmt::Result
    where
        K: AsRef<SmallJavaStr> + 'a,
        &'a V: SnbtDisplayable + 'a,
        I: IntoIterator<Item = &'a (K, V)>,
        I::IntoIter: ExactSizeIterator,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Data>: Display,
    {
        let mut iter = value.into_iter();

        if in_list
            && iter.len() == 1
            && let Some((k, v)) = iter.next()
            && k.as_ref().is_empty()
        {
            v.display(options).fmt(self)?;
            return Ok(());
        }

        match iter.next() {
            Some((k, v)) => {
                self.write_char('{')?;

                let inner =
                    |f: &mut Formatter<'_>, k: &'a SmallJavaStr, v: &'a V| -> std::fmt::Result {
                        f.write_snbt_str(options, k)?;
                        match f.alternate() {
                            true => f.write_str(": "),
                            false => f.write_char(':'),
                        }?;
                        v.display(options).fmt(f)?;

                        Ok(())
                    };

                inner(self, k.as_ref(), v)?;
                for (k, v) in iter {
                    self.write_comma()?;
                    inner(self, k.as_ref(), v)?;
                }

                self.write_char('}')
            }
            None => self.write_str("{}"),
        }
    }

    fn write_snbt_str(
        self,
        options: SnbtEncodeOptions,
        mut s: &JavaStr,
    ) -> Result<(), std::fmt::Error> {
        if s.is_empty() {
            self.write_str("\"\"")?;
        } else {
            let bytes = s.as_bytes();

            let escape = options.escape_sequences;
            let extended_escape = options.extended_escape_sequences;
            let quote_char = if char_may_start_unquoted(bytes[0])
                && !s.eq_ignore_ascii_case("true")
                && !s.eq_ignore_ascii_case("false")
                && bytes.iter().skip(1).all(|&c| char_may_be_unquoted(c))
            {
                None
            } else if options.single_quotes && {
                let (has_double, has_single) = s
                    .chars()
                    .fold((false, false), |(has_double, has_single), c| {
                        (has_double || c == '"', has_single || c == '\'')
                    });
                has_double && has_single
            } {
                Some('\'')
            } else {
                Some('"')
            };

            let quote = |f: &mut Formatter<'_>| {
                if let Some(c) = quote_char {
                    f.write_char(c)
                } else {
                    Ok(())
                }
            };

            quote(self)?;

            while let Some(c) = s.chars().next() {
                match c.len_utf8() {
                    1 => {
                        if escape && (c == '\\' || quote_char.is_some_and(|q| q == c)) {
                            self.write_char('\\')?;
                            self.write_char(c.as_char().ok_or(std::fmt::Error)?)?;
                            s = &s[1..];
                        } else if !extended_escape || (' '..='~').contains(&c) {
                            let len = 1 + s.as_bytes()[1..]
                                .iter()
                                .take_while(|&&c| {
                                    !(escape
                                        && (c == b'\\' || quote_char.is_some_and(|q| q as u8 == c)))
                                        && (!extended_escape || (b' '..=b'~').contains(&c))
                                })
                                .count();
                            self.write_str(s[..len].as_str().unwrap())?;
                            s = &s[len..];
                        } else {
                            self.write_str("\\x")?;
                            let bytes = u32::to_be_bytes(c.as_u32());
                            self.write_str(u8_to_hex(bytes[3]))?;
                            s = &s[1..];
                        }
                    }
                    n if let Some(c) = c.as_char() => {
                        self.write_char(c)?;
                        s = &s[n..];
                    }
                    2 if extended_escape => {
                        self.write_str("\\u")?;
                        let bytes = u32::to_be_bytes(c.as_u32());
                        self.write_str(u8_to_hex(bytes[2]))?;
                        self.write_str(u8_to_hex(bytes[3]))?;
                        s = &s[2..];
                    }
                    3 if extended_escape => {
                        self.write_str("\\U00")?;
                        let bytes = u32::to_be_bytes(c.as_u32());
                        self.write_str(u8_to_hex(bytes[1]))?;
                        self.write_str(u8_to_hex(bytes[2]))?;
                        self.write_str(u8_to_hex(bytes[3]))?;
                        s = &s[3..];
                    }
                    4 if extended_escape => {
                        self.write_str("\\U")?;
                        let bytes = u32::to_be_bytes(c.as_u32());
                        self.write_str(u8_to_hex(bytes[0]))?;
                        self.write_str(u8_to_hex(bytes[1]))?;
                        self.write_str(u8_to_hex(bytes[2]))?;
                        self.write_str(u8_to_hex(bytes[3]))?;
                        s = &s[4..];
                    }
                    _ => return Err(std::fmt::Error),
                }
            }

            quote(self)?;
        }

        Ok(())
    }
}

impl<T> Copy for SnbtDisplayer<T> where T: Copy {}

impl Display for SnbtDisplayer<&OwnedTag> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.data {
            OwnedTag::End => Ok(()),
            OwnedTag::Byte(v) => Integral::Byte(*v).fmt(f),
            OwnedTag::Short(v) => Integral::Short(*v).fmt(f),
            OwnedTag::Int(v) => Integral::Int(*v).fmt(f),
            OwnedTag::Long(v) => Integral::Long(*v).fmt(f),
            OwnedTag::Float(v) => Float::Single(*v).fmt(f),
            OwnedTag::Double(v) => Float::Double(*v).fmt(f),
            OwnedTag::ByteArray(v) => {
                f.write_str_alt("[B;", "[B; ")?;
                f.write_iter(v)?;
                f.write_char(']')
            }
            OwnedTag::String(v) => f.write_snbt_str(self.options, v),
            OwnedTag::List(v) => v.display(self.options).fmt(f),
            OwnedTag::Compound(v) => f.write_compound(v, self.options, false),
            OwnedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                } else {
                    f.write_char('[')?;
                }
                f.write_iter(v.iter())?;
                f.write_char(']')
            }
            OwnedTag::LongArray(v) => {
                if self.options.long_arrays {
                    f.write_str_alt("[L;", "[L; ")?;
                } else {
                    f.write_char('[')?;
                }
                f.write_iter(v.iter())?;
                f.write_char(']')
            }
        }
    }
}

impl Display for SnbtDisplayer<BorrowedTag<'_>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.data {
            BorrowedTag::End => Ok(()),
            BorrowedTag::Byte(v) => Integral::Byte(v).fmt(f),
            BorrowedTag::Short(v) => Integral::Short(v).fmt(f),
            BorrowedTag::Int(v) => Integral::Int(v).fmt(f),
            BorrowedTag::Long(v) => Integral::Long(v).fmt(f),
            BorrowedTag::Float(v) => Float::Single(v).fmt(f),
            BorrowedTag::Double(v) => Float::Double(v).fmt(f),
            BorrowedTag::ByteArray(v) => {
                f.write_str_alt("[B;", "[B; ")?;
                f.write_iter(v)?;
                f.write_char(']')
            }
            BorrowedTag::String(v) => f.write_snbt_str(self.options, v),
            BorrowedTag::List(v) => {
                if v.is_empty() {
                    f.write_str("[]")
                } else {
                    f.write_char('[')?;

                    match v {
                        BorrowedList::End(_) => Ok(()),
                        BorrowedList::Byte(v) => {
                            f.write_iter(v.iter().copied().map(Integral::Byte))
                        }
                        BorrowedList::Short(v) => {
                            f.write_iter(v.iter().copied().map(Integral::Short))
                        }
                        BorrowedList::Int(v) => f.write_iter(v.iter().copied().map(Integral::Int)),
                        BorrowedList::Long(v) => {
                            f.write_iter(v.iter().copied().map(Integral::Long))
                        }
                        BorrowedList::Float(v) => {
                            f.write_iter(v.iter().copied().map(Float::Single))
                        }
                        BorrowedList::Double(v) => {
                            f.write_iter(v.iter().copied().map(Float::Double))
                        }
                        BorrowedList::ByteArray(v) => {
                            let mut iter = v.iter();
                            if let Some(first) = iter.next() {
                                f.write_str_alt("[B;", "[B; ")?;
                                f.write_iter(first.iter())?;
                                f.write_char(']')?;
                                for e in iter {
                                    f.write_str_alt(",[B;", ", [B; ")?;
                                    f.write_iter(e.iter())?;
                                    f.write_char(']')?;
                                }
                            }
                            Ok(())
                        }
                        BorrowedList::String(v) => {
                            let mut iter = v.iter();
                            if let Some(first) = iter.next() {
                                f.write_snbt_str(self.options, first)?;
                                for e in iter {
                                    f.write_comma()?;
                                    f.write_snbt_str(self.options, e)?;
                                }
                            }
                            Ok(())
                        }
                        BorrowedList::List(v) => {
                            f.write_iter(v.iter().map(|v| v.display(self.options)))
                        }
                        BorrowedList::Compound(v) => {
                            let mut iter = v.iter();
                            if let Some(first) = iter.next() {
                                f.write_compound(first.iter(), self.options, true)?;
                                for e in iter {
                                    f.write_comma()?;
                                    f.write_compound(e.iter(), self.options, true)?;
                                }
                            }

                            Ok(())
                        }
                        BorrowedList::IntArray(v) => {
                            let mut iter = v.iter();
                            if let Some(first) = iter.next() {
                                if self.options.int_arrays {
                                    f.write_str_alt("[I;", "[I; ")?;
                                } else {
                                    f.write_char('[')?;
                                }
                                f.write_iter(first.iter())?;
                                f.write_char(']')?;
                                for e in iter {
                                    if self.options.int_arrays {
                                        f.write_str_alt(",[I;", ", [I; ")?;
                                    } else {
                                        f.write_str_alt(",[", ", [")?;
                                    }
                                    f.write_iter(e.iter())?;
                                    f.write_char(']')?;
                                }
                            }

                            Ok(())
                        }
                        BorrowedList::LongArray(v) => {
                            let mut iter = v.iter();
                            if let Some(first) = iter.next() {
                                if self.options.long_arrays {
                                    f.write_str_alt("[L;", "[L; ")?;
                                } else {
                                    f.write_char('[')?;
                                }
                                f.write_iter(first.iter())?;
                                f.write_char(']')?;
                                for e in iter {
                                    if self.options.long_arrays {
                                        f.write_str_alt(",[L;", ", [L; ")?;
                                    } else {
                                        f.write_str_alt(",[", ", [")?;
                                    }
                                    f.write_iter(e.iter())?;
                                    f.write_char(']')?;
                                }
                            }

                            Ok(())
                        }
                    }?;

                    f.write_char(']')
                }
            }
            BorrowedTag::Compound(v) => f.write_compound(v, self.options, true),
            BorrowedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                } else {
                    f.write_char('[')?;
                }
                f.write_iter(v.iter())?;
                f.write_char(']')
            }
            BorrowedTag::LongArray(v) => {
                if self.options.long_arrays {
                    f.write_str_alt("[L;", "[L; ")?;
                } else {
                    f.write_char('[')?;
                }
                f.write_iter(v.iter())?;
                f.write_char(']')
            }
        }
    }
}

impl<'a> Display for SnbtDisplayer<&'a CowTag<'a>> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.data {
            CowTag::Owned(v) => v.display(self.options).fmt(f),
            CowTag::Borrowed(v) => v.display(self.options).fmt(f),
        }
    }
}

impl Display for SnbtDisplayer<&OwnedList> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            f.write_str("[]")?;
            return Ok(());
        }

        f.write_char('[')?;

        match self.data {
            OwnedList::End(_) => Ok(()),
            OwnedList::Byte(v) => f.write_iter(v.iter().copied().map(Integral::Byte)),
            OwnedList::Short(v) => f.write_iter(v.iter().copied().map(Integral::Short)),
            OwnedList::Int(v) => f.write_iter(v),
            OwnedList::Long(v) => f.write_iter(v.iter().copied().map(Integral::Long)),
            OwnedList::Float(v) => f.write_iter(v.iter().copied().map(Float::Single)),
            OwnedList::Double(v) => f.write_iter(v.iter().copied().map(Float::Double)),
            OwnedList::ByteArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_str_alt("[B;", "[B; ")?;
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        f.write_str_alt(",[B;", ", [B; ")?;
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            OwnedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_snbt_str(self.options, first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_snbt_str(self.options, e)?;
                    }
                }

                Ok(())
            }
            OwnedList::List(v) => f.write_iter(v.iter().map(|v| v.display(self.options))),
            OwnedList::Compound(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_compound(first, self.options, true)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_compound(e, self.options, true)?;
                    }
                }

                Ok(())
            }
            OwnedList::IntArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.int_arrays {
                        f.write_str_alt("[I;", "[I; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.int_arrays {
                            f.write_str_alt(",[I;", ", [I; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            OwnedList::LongArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.long_arrays {
                        f.write_str_alt("[L;", "[L; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.long_arrays {
                            f.write_str_alt(",[L;", ", [L; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
        }?;

        f.write_char(']')
    }
}

impl Display for SnbtDisplayer<BorrowedList<'_>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            f.write_str("[]")?;
            return Ok(());
        }

        f.write_char('[')?;

        match self.data {
            BorrowedList::End(_) => Ok(()),
            BorrowedList::Byte(v) => f.write_iter(v.iter().copied().map(Integral::Byte)),
            BorrowedList::Short(v) => f.write_iter(v.iter().copied().map(Integral::Short)),
            BorrowedList::Int(v) => f.write_iter(v),
            BorrowedList::Long(v) => f.write_iter(v.iter().copied().map(Integral::Long)),
            BorrowedList::Float(v) => f.write_iter(v.iter().copied().map(Float::Single)),
            BorrowedList::Double(v) => f.write_iter(v.iter().copied().map(Float::Double)),
            BorrowedList::ByteArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_str_alt("[B;", "[B; ")?;
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        f.write_str_alt(",[B;", ", [B; ")?;
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            BorrowedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_snbt_str(self.options, first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_snbt_str(self.options, e)?;
                    }
                }

                Ok(())
            }
            BorrowedList::List(v) => f.write_iter(v.iter().map(|v| v.display(self.options))),
            BorrowedList::Compound(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_compound(first.iter(), self.options, true)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_compound(e.iter(), self.options, true)?;
                    }
                }

                Ok(())
            }
            BorrowedList::IntArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.int_arrays {
                        f.write_str_alt("[I;", "[I; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.int_arrays {
                            f.write_str_alt(",[I;", ", [I; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            BorrowedList::LongArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.long_arrays {
                        f.write_str_alt("[L;", "[L; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.long_arrays {
                            f.write_str_alt(",[L;", ", [L; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
        }?;

        f.write_char(']')
    }
}

impl<'a> Display for SnbtDisplayer<&'a CowList<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            f.write_str("[]")?;
            return Ok(());
        }

        f.write_char('[')?;

        match self.data {
            CowList::End(_) => Ok(()),
            CowList::Byte(v) => f.write_iter(v.iter().copied().map(Integral::Byte)),
            CowList::Short(v) => f.write_iter(v.iter().copied().map(Integral::Short)),
            CowList::Int(v) => f.write_iter(v.iter()),
            CowList::Long(v) => f.write_iter(v.iter().copied().map(Integral::Long)),
            CowList::Float(v) => f.write_iter(v.iter().copied().map(Float::Single)),
            CowList::Double(v) => f.write_iter(v.iter().copied().map(Float::Double)),
            CowList::ByteArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_str_alt("[B;", "[B; ")?;
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        f.write_str_alt(",[B;", ", [B; ")?;
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            CowList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_snbt_str(self.options, first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_snbt_str(self.options, e)?;
                    }
                }

                Ok(())
            }
            CowList::List(v) => f.write_iter(v.iter().map(|v| v.display(self.options))),
            CowList::Compound(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.write_compound(first.iter(), self.options, true)?;
                    for e in iter {
                        f.write_comma()?;
                        f.write_compound(e.iter(), self.options, true)?;
                    }
                }

                Ok(())
            }
            CowList::IntArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.int_arrays {
                        f.write_str_alt("[I;", "[I; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.int_arrays {
                            f.write_str_alt(",[I;", ", [I; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
            CowList::LongArray(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    if self.options.long_arrays {
                        f.write_str_alt("[L;", "[L; ")?;
                    } else {
                        f.write_char('[')?;
                    }
                    f.write_iter(first.iter())?;
                    f.write_char(']')?;
                    for e in iter {
                        if self.options.long_arrays {
                            f.write_str_alt(",[L;", ", [L; ")?;
                        } else {
                            f.write_str_alt(",[", ", [")?;
                        }
                        f.write_iter(e.iter())?;
                        f.write_char(']')?;
                    }
                }

                Ok(())
            }
        }?;

        f.write_char(']')
    }
}

#[inline]
fn u8_to_hex(v: u8) -> &'static str {
    &"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff"
        [(v as usize) << 1..=((v as usize) << 1) + 1]
}
