//! Encoding NBT tags into SNBT.

use std::{
    borrow::Cow,
    fmt::{Display, Formatter},
};

use crate::{
    BorrowedTag, OwnedTag,
    list::{BorrowedList, CowList, OwnedList},
    numeric::{Float, Integral},
    snbt::SnbtEncodeOptions,
    tag::CowTag,
};

/// Wrapper of an NBT value and [`SnbtEncodeOptions`] that implements [`Display`]
///
/// Does not deduplicate compounds with duplicate keys, handle it before displaying if needed.
pub struct SnbtDisplayer<T> {
    pub data: T,
    pub options: SnbtEncodeOptions,
}

pub trait SnbtDisplayable: Sized {
    type Output;

    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Output>;
}

trait WriteExt: Sized {
    fn debug_str(self, v: &str) -> std::fmt::Result;

    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result;

    fn write_comma(self) -> std::fmt::Result {
        self.write_str_alt(",", ", ")
    }

    fn write_cont(self, value: impl Display) -> std::fmt::Result;

    fn write_iter<E: Display>(self, value: impl IntoIterator<Item = E>) -> std::fmt::Result;

    fn write_compound<'a, K, V>(
        self,
        value: impl IntoIterator<Item = &'a (K, V)>,
        options: SnbtEncodeOptions,
    ) -> std::fmt::Result
    where
        K: AsRef<str> + 'a,
        &'a V: SnbtDisplayable + 'a,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Output>: std::fmt::Display;
}

impl WriteExt for &mut Formatter<'_> {
    fn debug_str(self, v: &str) -> std::fmt::Result {
        write!(self, "{v:?}")
    }

    fn write_str_alt(self, def: &str, alt: &str) -> std::fmt::Result {
        self.write_str(match self.alternate() {
            true => alt,
            false => def,
        })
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

    fn write_compound<'a, K, V>(
        self,
        value: impl IntoIterator<Item = &'a (K, V)>,
        options: SnbtEncodeOptions,
    ) -> std::fmt::Result
    where
        K: AsRef<str> + 'a,
        &'a V: SnbtDisplayable + 'a,
        SnbtDisplayer<<&'a V as SnbtDisplayable>::Output>: std::fmt::Display,
    {
        let mut iter = value.into_iter();
        match iter.next() {
            Some((k, v)) => {
                self.write_str("{")?;

                let inner = |f: &mut Formatter<'_>, k: &'a str, v: &'a V| -> std::fmt::Result {
                    f.debug_str(k)?;
                    f.write_str_alt(":", ": ")?;
                    v.display(options).fmt(f)
                };

                inner(self, k.as_ref(), v)?;
                for (k, v) in iter {
                    self.write_comma()?;
                    inner(self, k.as_ref(), v)?;
                }

                self.write_str("}")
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
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
                f.write_str("]")
            }
            OwnedTag::String(v) => f.debug_str(v),
            OwnedTag::List(v) => v.display(self.options).fmt(f),
            OwnedTag::Compound(v) => f.write_compound(v, self.options),
            OwnedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                    f.write_iter(v)?;
                    f.write_str("]")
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
                    f.write_str("]")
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
                f.write_str("]")
            }
            BorrowedTag::String(v) => f.debug_str(v),
            BorrowedTag::List(v) => {
                f.write_str("[")?;
                if v.is_empty() {
                    if let BorrowedList::Compound(compounds) = v
                        && compounds
                            .iter()
                            .all(|compound| compound.len() == 1 && compound[0].0.is_empty())
                    {
                        f.write_iter(compounds.iter().map(|e| e[0].1.display(self.options)))?;
                        f.write_str("]")?;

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
                        BorrowedList::End(_) => {}
                        BorrowedList::Byte(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::Short(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::Int(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::Long(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::Float(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::Double(v) => {
                            fmt(f, v.iter().copied(), self.options)?;
                        }
                        BorrowedList::ByteArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                        }
                        BorrowedList::String(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                        }
                        BorrowedList::List(v) => {
                            f.write_iter(v.iter().map(|v| v.display(self.options)))?;
                        }
                        BorrowedList::Compound(v) => {
                            f.write_str("[")?;

                            let fmt =
                                |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e
                                    .len()
                                {
                                    0 => f.write_str("{}"),
                                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                                        e[0].1.display(self.options).fmt(f)
                                    }
                                    _ => f.write_compound(e, self.options),
                                };

                            let mut iter = v.iter();
                            fmt(f, iter.next().unwrap())?;
                            for e in iter {
                                f.write_comma()?;
                                fmt(f, e)?;
                            }

                            f.write_str("]")?;
                        }
                        BorrowedList::IntArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                        }
                        BorrowedList::LongArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                            }
                        }
                    }
                }

                f.write_str("]")
            }
            BorrowedTag::Compound(v) => f.write_compound(v, self.options),
            BorrowedTag::IntArray(v) => {
                if self.options.int_arrays {
                    f.write_str_alt("[I;", "[I; ")?;
                    f.write_iter(v.iter())?;
                    f.write_str("]")
                } else {
                    BorrowedList::from(v).display(self.options).fmt(f)
                }
            }
            BorrowedTag::LongArray(v) => {
                if self.options.long_arrays {
                    f.write_str_alt("[L;", "[L; ")?;
                    f.write_iter(v.iter())?;
                    f.write_str("]")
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

        f.write_str("[")?;

        match self.data {
            OwnedList::End(_) => {}
            OwnedList::Byte(v) => {
                f.write_iter(v.iter().copied().map(Integral::Byte))?;
            }
            OwnedList::Short(v) => {
                f.write_iter(v.iter().copied().map(Integral::Short))?;
            }
            OwnedList::Int(v) => {
                f.write_iter(v)?;
            }
            OwnedList::Long(v) => {
                f.write_iter(v.iter().copied().map(Integral::Long))?;
            }
            OwnedList::Float(v) => {
                f.write_iter(v.iter().copied().map(Float::Single))?;
            }
            OwnedList::Double(v) => {
                f.write_iter(v.iter().copied().map(Float::Double))?;
            }
            OwnedList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }
            }
            OwnedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.debug_str(first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.debug_str(e)?;
                    }
                }
            }
            OwnedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }
            }
            OwnedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &[(String, OwnedTag)]| match e.len() {
                    0 => f.write_str("{}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }
            }
            OwnedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }
            }
            OwnedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_slice()).display(self.options))?;
                }
            }
        }

        f.write_str("]")
    }
}

impl<'a> Display for SnbtDisplayer<BorrowedList<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            f.write_str("[]")?;
            return Ok(());
        }

        f.write_str("[")?;

        match self.data {
            BorrowedList::End(_) => {}
            BorrowedList::Byte(v) => {
                f.write_iter(v.iter().copied().map(Integral::Byte))?;
            }
            BorrowedList::Short(v) => {
                f.write_iter(v.iter().copied().map(Integral::Short))?;
            }
            BorrowedList::Int(v) => {
                f.write_iter(v)?;
            }
            BorrowedList::Long(v) => {
                f.write_iter(v.iter().copied().map(Integral::Long))?;
            }
            BorrowedList::Float(v) => {
                f.write_iter(v.iter().copied().map(Float::Single))?;
            }
            BorrowedList::Double(v) => {
                f.write_iter(v.iter().copied().map(Float::Double))?;
            }
            BorrowedList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
            BorrowedList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.debug_str(first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.debug_str(e)?;
                    }
                }
            }
            BorrowedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }
            }
            BorrowedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => f.write_str("{}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }
            }
            BorrowedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
            BorrowedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
        }

        f.write_str("]")
    }
}

impl<'a> Display for SnbtDisplayer<&'a CowList<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            f.write_str("[]")?;
            return Ok(());
        }

        f.write_str("[")?;

        match self.data {
            CowList::End(_) => {}
            CowList::Byte(v) => {
                f.write_iter(v.iter().copied().map(Integral::Byte))?;
            }
            CowList::Short(v) => {
                f.write_iter(v.iter().copied().map(Integral::Short))?;
            }
            CowList::Int(v) => {
                f.write_iter(v.iter())?;
            }
            CowList::Long(v) => {
                f.write_iter(v.iter().copied().map(Integral::Long))?;
            }
            CowList::Float(v) => {
                f.write_iter(v.iter().copied().map(Float::Single))?;
            }
            CowList::Double(v) => {
                f.write_iter(v.iter().copied().map(Float::Double))?;
            }
            CowList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
            CowList::String(v) => {
                let mut iter = v.iter();
                if let Some(first) = iter.next() {
                    f.debug_str(first)?;
                    for e in iter {
                        f.write_comma()?;
                        f.debug_str(e)?;
                    }
                }
            }
            CowList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    f.write_cont(e.display(self.options))?;
                }
            }
            CowList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => f.write_str("{{}}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => f.write_compound(e, self.options),
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    f.write_comma()?;
                    fmt(f, e)?;
                }
            }
            CowList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
            CowList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    f.write_cont(BorrowedTag::from(e.as_ref()).display(self.options))?;
                }
            }
        }

        f.write_str("]")
    }
}
