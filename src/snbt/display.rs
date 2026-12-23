//! Encoding NBT tags into SNBT.

use std::{
    borrow::Cow,
    fmt::{Display, Formatter, Write},
};

use compact_str::CompactString;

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
pub struct SnbtDisplayer<T> {
    pub data: T,
    pub options: SnbtEncodeOptions,
}

pub trait SnbtDisplayable: Sized {
    type Output;

    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Output>;
}

trait WriteExt: Sized {
    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result;

    fn write_comma(self) -> std::fmt::Result;

    fn write_cont(self, value: impl Display) -> std::fmt::Result;

    fn write_iter<E: Display>(self, value: impl IntoIterator<Item = E>) -> std::fmt::Result;

    fn write_compound<'a, K, V, I>(
        self,
        value: I,
        options: SnbtEncodeOptions,
        in_list: bool,
    ) -> std::fmt::Result
    where
        K: AsRef<str> + 'a,
        &'a V: SnbtDisplayable + 'a,
        I: IntoIterator<Item = &'a (K, V)>,
        I::IntoIter: ExactSizeIterator,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Output>: std::fmt::Display;
}

impl WriteExt for &mut Formatter<'_> {
    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result {
        self.write_str(match self.alternate() {
            true => alt,
            false => def,
        })
    }

    fn write_comma(self) -> std::fmt::Result {
        match self.alternate() {
            true => self.write_str(", "),
            false => self.write_char(','),
        }
    }

    fn write_cont(self, value: impl Display) -> std::fmt::Result {
        self.write_comma()?;
        value.fmt(self)
    }

    fn write_iter<E: Display>(self, value: impl IntoIterator<Item = E>) -> std::fmt::Result {
        let mut iter = value.into_iter();
        if let Some(first) = iter.next() {
            first.fmt(self)?;
            for e in iter {
                self.write_cont(e)?;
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
        K: AsRef<str> + 'a,
        &'a V: SnbtDisplayable + 'a,
        I: IntoIterator<Item = &'a (K, V)>,
        I::IntoIter: ExactSizeIterator,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Output>: Display,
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

                let inner = |f: &mut Formatter<'_>, k: &'a str, v: &'a V| -> std::fmt::Result {
                    BorrowedTag::String(k).display(options).fmt(f)?;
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
}

impl<T> Clone for SnbtDisplayer<T>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            options: self.options,
        }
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
            OwnedTag::String(v) => {
                let options = self.options;
                BorrowedTag::String(v).display(options).fmt(f)
            }
            OwnedTag::List(v) => v.display(self.options).fmt(f),
            OwnedTag::Compound(v) => f.write_compound(v, self.options, false),
            OwnedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                    f.write_iter(v)?;
                    f.write_char(']')
                } else {
                    BorrowedList::from(v.as_slice())
                        .display(self.options)
                        .fmt(f)
                }
            }
            OwnedTag::LongArray(v) => {
                if self.options.long_arrays {
                    f.write_str_alt("[L;", "[L; ")?;
                    f.write_iter(v)?;
                    f.write_char(']')
                } else {
                    BorrowedList::from(v.as_slice())
                        .display(self.options)
                        .fmt(f)
                }
            }
        }
    }
}

impl<'a> Display for SnbtDisplayer<BorrowedTag<'a>> {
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
            BorrowedTag::String(mut v) => {
                if v.is_empty() {
                    f.write_str("\"\"")?;
                } else {
                    let bytes = v.as_bytes();

                    let escape = self.options.escape_sequences;
                    let extended_escape = self.options.extended_escape_sequences;
                    let quote_char = if char_may_start_unquoted(bytes[0])
                        && !v.eq_ignore_ascii_case("true")
                        && !v.eq_ignore_ascii_case("false")
                        && bytes.iter().skip(1).all(|&c| char_may_be_unquoted(c))
                    {
                        None
                    } else if self.options.single_quotes && {
                        let (has_double, has_single) =
                            v.chars()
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

                    quote(f)?;

                    while let Some(c) = v.chars().next() {
                        match c.len_utf8() {
                            1 => {
                                if escape && (c == '\\' || quote_char.is_some_and(|q| q == c)) {
                                    f.write_char('\\')?;
                                    f.write_char(c)?;
                                    v = &v[1..];
                                } else if !extended_escape || (' '..='~').contains(&c) {
                                    let len = 1 + v.as_bytes()[1..]
                                        .iter()
                                        .take_while(|&&c| {
                                            !(escape
                                                && (c == b'\\'
                                                    || quote_char.is_some_and(|q| q as u8 == c)))
                                                && (!extended_escape || (b' '..=b'~').contains(&c))
                                        })
                                        .count();
                                    f.write_str(&v[..len])?;
                                    v = &v[len..];
                                } else {
                                    f.write_str("\\x")?;
                                    f.write_str(u8_to_hex(c as u8))?;
                                    v = &v[1..];
                                }
                            }
                            2 if extended_escape => {
                                f.write_str("\\u")?;
                                let bytes = u16::to_be_bytes(c as u16);
                                f.write_str(u8_to_hex(bytes[0]))?;
                                f.write_str(u8_to_hex(bytes[1]))?;
                                v = &v[2..];
                            }
                            3 if extended_escape => {
                                f.write_str("\\U00")?;
                                let bytes = u32::to_be_bytes(c as u32);
                                f.write_str(u8_to_hex(bytes[1]))?;
                                f.write_str(u8_to_hex(bytes[2]))?;
                                f.write_str(u8_to_hex(bytes[3]))?;
                                v = &v[3..];
                            }
                            4 if extended_escape => {
                                f.write_str("\\U")?;
                                let bytes = u32::to_be_bytes(c as u32);
                                f.write_str(u8_to_hex(bytes[0]))?;
                                f.write_str(u8_to_hex(bytes[1]))?;
                                f.write_str(u8_to_hex(bytes[2]))?;
                                f.write_str(u8_to_hex(bytes[3]))?;
                                v = &v[4..];
                            }
                            _ => {
                                f.write_char(c)?;
                            }
                        }
                    }

                    quote(f)?;
                }

                Ok(())
            }
            BorrowedTag::List(v) => {
                f.write_char('[')?;
                if v.is_empty() {
                    if let BorrowedList::Compound(compounds) = v {
                        let fmt =
                            |f: &mut std::fmt::Formatter<'_>,
                             e: &'a [(Cow<'a, str>, CowTag<'a>)]| {
                                if e.len() == 1 && e[0].0.is_empty() {
                                    e[0].1.display(self.options).fmt(f)
                                } else {
                                    BorrowedTag::Compound(e).display(self.options).fmt(f)
                                }
                            };

                        let mut iter = compounds.iter();
                        if let Some(first) = iter.next() {
                            fmt(f, first)?;
                            for e in iter {
                                f.write_comma()?;
                                fmt(f, e)?;
                            }
                        }

                        f.write_char(']')?;

                        return Ok(());
                    }

                    fn fmt<T>(
                        f: &mut Formatter<'_>,
                        v: impl Iterator<Item = T>,
                        options: SnbtEncodeOptions,
                    ) -> std::fmt::Result
                    where
                        OwnedTag: From<T>,
                    {
                        let mut iter = v.into_iter();
                        OwnedTag::from(iter.next().unwrap())
                            .display(options)
                            .fmt(f)?;
                        for e in iter {
                            fn inner(
                                f: &mut Formatter<'_>,
                                v: SnbtDisplayer<&'_ OwnedTag>,
                            ) -> std::fmt::Result {
                                f.write_cont(v)
                            }

                            inner(f, OwnedTag::from(e).display(options))?;
                        }

                        Ok(())
                    }

                    match v {
                        BorrowedList::End(_) => Ok(()),
                        BorrowedList::Byte(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::Short(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::Int(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::Long(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::Float(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::Double(v) => fmt(f, v.iter().copied(), self.options),
                        BorrowedList::ByteArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                            Ok(())
                        }
                        BorrowedList::String(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                            Ok(())
                        }
                        BorrowedList::List(v) => {
                            f.write_iter(v.iter().map(|v| v.display(self.options)))
                        }
                        BorrowedList::Compound(v) => {
                            f.write_char('[')?;

                            let fmt =
                                |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e
                                    .len()
                                {
                                    0 => f.write_str("{}"),
                                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                                        e[0].1.display(self.options).fmt(f)
                                    }
                                    _ => f.write_compound(e, self.options, true),
                                };

                            let mut iter = v.iter();
                            fmt(f, iter.next().unwrap())?;
                            for e in iter {
                                f.write_comma()?;
                                fmt(f, e)?;
                            }

                            f.write_char(']')
                        }
                        BorrowedList::IntArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }

                            Ok(())
                        }
                        BorrowedList::LongArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }

                            Ok(())
                        }
                    }?
                }

                f.write_char(']')
            }
            BorrowedTag::Compound(v) => f.write_compound(v, self.options, true),
            BorrowedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                    f.write_iter(v.iter())?;
                    f.write_char(']')
                } else {
                    BorrowedList::from(v).display(self.options).fmt(f)
                }
            }
            BorrowedTag::LongArray(v) => {
                if self.options.long_arrays {
                    f.write_str_alt("[L;", "[L; ")?;
                    f.write_iter(v.iter())?;
                    f.write_char(']')
                } else {
                    BorrowedList::from(v).display(self.options).fmt(f)
                }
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
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }

                Ok(())
            }
            OwnedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    {
                        let options = self.options;
                        BorrowedTag::String(first).display(options).fmt(f)
                    }?;
                    for e in iter {
                        f.write_comma()?;
                        {
                            let options = self.options;
                            BorrowedTag::String(e).display(options).fmt(f)
                        }?;
                    }
                }

                Ok(())
            }
            OwnedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }

                Ok(())
            }
            OwnedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &[(CompactString, OwnedTag)]| match e.len() {
                    0 => f.write_str("{}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options, true),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }

                Ok(())
            }
            OwnedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }

                Ok(())
            }
            OwnedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }

                Ok(())
            }
        }?;

        f.write_char(']')
    }
}

impl<'a> Display for SnbtDisplayer<BorrowedList<'a>> {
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
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }

                Ok(())
            }
            BorrowedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    {
                        let options = self.options;
                        BorrowedTag::String(first).display(options).fmt(f)
                    }?;
                    for e in iter {
                        f.write_comma()?;
                        {
                            let options = self.options;
                            BorrowedTag::String(e).display(options).fmt(f)
                        }?;
                    }
                }

                Ok(())
            }
            BorrowedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }

                Ok(())
            }
            BorrowedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => f.write_str("{}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options, true),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }

                Ok(())
            }
            BorrowedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }

                Ok(())
            }
            BorrowedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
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
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }

                Ok(())
            }
            CowList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    {
                        let options = self.options;
                        BorrowedTag::String(first).display(options).fmt(f)
                    }?;
                    for e in iter {
                        f.write_comma()?;
                        {
                            let options = self.options;
                            BorrowedTag::String(e).display(options).fmt(f)
                        }?;
                    }
                }

                Ok(())
            }
            CowList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }

                Ok(())
            }
            CowList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => f.write_str("{{}}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options, true),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }

                Ok(())
            }
            CowList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }

                Ok(())
            }
            CowList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }

                Ok(())
            }
        }?;

        f.write_char(']')
    }
}

fn u8_to_hex(v: u8) -> &'static str {
    match v {
        0 => "00",
        1 => "01",
        2 => "02",
        3 => "03",
        4 => "04",
        5 => "05",
        6 => "06",
        7 => "07",
        8 => "08",
        9 => "09",
        10 => "0a",
        11 => "0b",
        12 => "0c",
        13 => "0d",
        14 => "0e",
        15 => "0f",
        16 => "10",
        17 => "11",
        18 => "12",
        19 => "13",
        20 => "14",
        21 => "15",
        22 => "16",
        23 => "17",
        24 => "18",
        25 => "19",
        26 => "1a",
        27 => "1b",
        28 => "1c",
        29 => "1d",
        30 => "1e",
        31 => "1f",
        32 => "20",
        33 => "21",
        34 => "22",
        35 => "23",
        36 => "24",
        37 => "25",
        38 => "26",
        39 => "27",
        40 => "28",
        41 => "29",
        42 => "2a",
        43 => "2b",
        44 => "2c",
        45 => "2d",
        46 => "2e",
        47 => "2f",
        48 => "30",
        49 => "31",
        50 => "32",
        51 => "33",
        52 => "34",
        53 => "35",
        54 => "36",
        55 => "37",
        56 => "38",
        57 => "39",
        58 => "3a",
        59 => "3b",
        60 => "3c",
        61 => "3d",
        62 => "3e",
        63 => "3f",
        64 => "40",
        65 => "41",
        66 => "42",
        67 => "43",
        68 => "44",
        69 => "45",
        70 => "46",
        71 => "47",
        72 => "48",
        73 => "49",
        74 => "4a",
        75 => "4b",
        76 => "4c",
        77 => "4d",
        78 => "4e",
        79 => "4f",
        80 => "50",
        81 => "51",
        82 => "52",
        83 => "53",
        84 => "54",
        85 => "55",
        86 => "56",
        87 => "57",
        88 => "58",
        89 => "59",
        90 => "5a",
        91 => "5b",
        92 => "5c",
        93 => "5d",
        94 => "5e",
        95 => "5f",
        96 => "60",
        97 => "61",
        98 => "62",
        99 => "63",
        100 => "64",
        101 => "65",
        102 => "66",
        103 => "67",
        104 => "68",
        105 => "69",
        106 => "6a",
        107 => "6b",
        108 => "6c",
        109 => "6d",
        110 => "6e",
        111 => "6f",
        112 => "70",
        113 => "71",
        114 => "72",
        115 => "73",
        116 => "74",
        117 => "75",
        118 => "76",
        119 => "77",
        120 => "78",
        121 => "79",
        122 => "7a",
        123 => "7b",
        124 => "7c",
        125 => "7d",
        126 => "7e",
        127 => "7f",
        128 => "80",
        129 => "81",
        130 => "82",
        131 => "83",
        132 => "84",
        133 => "85",
        134 => "86",
        135 => "87",
        136 => "88",
        137 => "89",
        138 => "8a",
        139 => "8b",
        140 => "8c",
        141 => "8d",
        142 => "8e",
        143 => "8f",
        144 => "90",
        145 => "91",
        146 => "92",
        147 => "93",
        148 => "94",
        149 => "95",
        150 => "96",
        151 => "97",
        152 => "98",
        153 => "99",
        154 => "9a",
        155 => "9b",
        156 => "9c",
        157 => "9d",
        158 => "9e",
        159 => "9f",
        160 => "a0",
        161 => "a1",
        162 => "a2",
        163 => "a3",
        164 => "a4",
        165 => "a5",
        166 => "a6",
        167 => "a7",
        168 => "a8",
        169 => "a9",
        170 => "aa",
        171 => "ab",
        172 => "ac",
        173 => "ad",
        174 => "ae",
        175 => "af",
        176 => "b0",
        177 => "b1",
        178 => "b2",
        179 => "b3",
        180 => "b4",
        181 => "b5",
        182 => "b6",
        183 => "b7",
        184 => "b8",
        185 => "b9",
        186 => "ba",
        187 => "bb",
        188 => "bc",
        189 => "bd",
        190 => "be",
        191 => "bf",
        192 => "c0",
        193 => "c1",
        194 => "c2",
        195 => "c3",
        196 => "c4",
        197 => "c5",
        198 => "c6",
        199 => "c7",
        200 => "c8",
        201 => "c9",
        202 => "ca",
        203 => "cb",
        204 => "cc",
        205 => "cd",
        206 => "ce",
        207 => "cf",
        208 => "d0",
        209 => "d1",
        210 => "d2",
        211 => "d3",
        212 => "d4",
        213 => "d5",
        214 => "d6",
        215 => "d7",
        216 => "d8",
        217 => "d9",
        218 => "da",
        219 => "db",
        220 => "dc",
        221 => "dd",
        222 => "de",
        223 => "df",
        224 => "e0",
        225 => "e1",
        226 => "e2",
        227 => "e3",
        228 => "e4",
        229 => "e5",
        230 => "e6",
        231 => "e7",
        232 => "e8",
        233 => "e9",
        234 => "ea",
        235 => "eb",
        236 => "ec",
        237 => "ed",
        238 => "ee",
        239 => "ef",
        240 => "f0",
        241 => "f1",
        242 => "f2",
        243 => "f3",
        244 => "f4",
        245 => "f5",
        246 => "f6",
        247 => "f7",
        248 => "f8",
        249 => "f9",
        250 => "fa",
        251 => "fb",
        252 => "fc",
        253 => "fd",
        254 => "fe",
        255 => "ff",
    }
}
