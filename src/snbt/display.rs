//! Encoding NBT tags into SNBT.

use std::{
    borrow::Cow,
    fmt::{Display, Formatter, Pointer},
};

use crate::{
    BorrowedTag, OwnedTag,
    list::{BorrowedList, CowList, OwnedList},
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

macro_rules! write_alt {
    ($dst:ident, $default:literal, $alternate:literal$(, $($arg:tt)*)?) => {
        match $dst.alternate() {
            true => $dst.write_fmt(::std::format_args!($alternate$(, $($arg)*)?)),
            false => $dst.write_fmt(::std::format_args!($default$(, $($arg)*)?)),
        }
    };
    ($($arg:tt)*) => {
        compile_error!("requires a destination and format arguments, like `write_alt!(dest, \"default_format\", \"alt_format\", args...)`")
    };
}

macro_rules! write_iter {
    ($dst:ident, $default:literal, $alternate:literal, $iter:expr) => {{
        let mut iter = $iter;
        match iter.next() {
            Some(first) => match $dst.alternate() {
                true => {
                    $dst.write_fmt(::std::format_args!($alternate, first))?;
                    for e in iter {
                        $dst.write_fmt(::std::format_args!(concat!(", ", $alternate), e))?;
                    }
                }
                false => {
                    $dst.write_fmt(::std::format_args!($default, first))?;
                    for e in iter {
                        $dst.write_fmt(::std::format_args!(concat!(",", $default), e))?;
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }};
    ($dst:ident, $format:literal, $iter:expr) => {{
        write_iter!($dst, $format, $format, $iter)
    }};
    ($dst:ident, $iter:expr) => {{
        write_iter!($dst, "{}", $iter)
    }};
    ($($arg:tt)*) => {
        compile_error!("requires a destination and format arguments, like `write_iter!(dest, \"default_format\", \"alt_format\", iter)`")
    };
}

impl<T, U> Display for SnbtDisplayer<Result<T, U>>
where
    T: Copy,
    U: Copy,
    SnbtDisplayer<T>: Display,
    SnbtDisplayer<U>: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.data {
            Ok(data) => SnbtDisplayer {
                data,
                options: self.options,
            }
            .fmt(f),
            Err(data) => SnbtDisplayer {
                data,
                options: self.options,
            }
            .fmt(f),
        }
    }
}

impl Display for SnbtDisplayer<&OwnedTag> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.data {
            OwnedTag::End => Ok(()),
            OwnedTag::Byte(v) => write!(f, "{v}B"),
            OwnedTag::Short(v) => write!(f, "{v}S"),
            OwnedTag::Int(v) => write!(f, "{v}"),
            OwnedTag::Long(v) => write!(f, "{v}L"),
            OwnedTag::Float(v) => write!(f, "{v}F"),
            OwnedTag::Double(v) => write!(f, "{v}D"),
            OwnedTag::ByteArray(v) => {
                write_alt!(f, "[B;", "[B; ")?;
                write_iter!(f, v.iter())?;
                write!(f, "]")
            }
            OwnedTag::String(v) => write!(f, "{v:?}"),
            OwnedTag::List(v) => v.display(self.options).fmt(f),
            OwnedTag::Compound(v) => {
                write!(f, "{{")?;
                if !v.is_empty() {
                    let mut iter = v.iter();
                    let first = &iter.next().unwrap();
                    write_alt!(
                        f,
                        "{:?}:{}",
                        "{:?}: {:#}",
                        first.0,
                        first.1.display(self.options)
                    )?;
                    for (k, v) in iter {
                        write_alt!(f, ",{k:?}:{}", ", {k:?}: {:#}", v.display(self.options))?;
                    }
                }
                write!(f, "}}")
            }
            OwnedTag::IntArray(v) => {
                if self.options.int_arrays {
                    write_alt!(f, "[I;", "[I; ")?;
                    write_iter!(f, v.iter())?;
                    write!(f, "]")
                } else {
                    BorrowedList::from(v.as_slice())
                        .display(self.options)
                        .fmt(f)
                }
            }
            OwnedTag::LongArray(v) => {
                if self.options.long_arrays {
                    write_alt!(f, "[L;", "[L; ")?;
                    write_iter!(f, v.iter())?;
                    write!(f, "]")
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
            BorrowedTag::Byte(v) => write!(f, "{v}B"),
            BorrowedTag::Short(v) => write!(f, "{v}S"),
            BorrowedTag::Int(v) => write!(f, "{v}"),
            BorrowedTag::Long(v) => write!(f, "{v}L"),
            BorrowedTag::Float(v) => write!(f, "{v}F"),
            BorrowedTag::Double(v) => write!(f, "{v}D"),
            BorrowedTag::ByteArray(v) => {
                write_alt!(f, "[B;", "[B; ")?;
                write_iter!(f, v.iter())?;
                write!(f, "]")
            }
            BorrowedTag::String(v) => write!(f, "{v:?}"),
            BorrowedTag::List(v) => {
                write!(f, "[")?;
                if !v.is_empty() {
                    if let BorrowedList::Compound(compounds) = v
                        && compounds
                            .iter()
                            .all(|compound| compound.len() == 1 && compound[0].0.is_empty())
                    {
                        write_iter!(
                            f,
                            "{}",
                            "{:#}",
                            compounds.iter().map(|e| e[0].1.display(self.options))
                        )?;
                        write!(f, "]")?;

                        return Ok(());
                    }

                    match v {
                        BorrowedList::End(_) => {}
                        BorrowedList::Byte(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::Short(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::Int(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::Long(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::Float(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::Double(v) => {
                            let mut iter = v.iter();
                            OwnedTag::from(*iter.next().unwrap())
                                .display(self.options)
                                .fmt(f)?;
                            for &e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    OwnedTag::from(e).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::ByteArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    BorrowedTag::from(e.as_ref()).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::String(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    BorrowedTag::from(e.as_ref()).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::List(v) => {
                            write_iter!(
                                f,
                                "{}",
                                "{:#}",
                                v.iter().map(|v| v.display(self.options))
                            )?;
                        }
                        BorrowedList::Compound(v) => {
                            write!(f, "[")?;

                            let fmt =
                                |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e
                                    .len()
                                {
                                    0 => write!(f, "{{}}"),
                                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                                        e[0].1.display(self.options).fmt(f)
                                    }
                                    _ => {
                                        write!(f, "{{")?;
                                        let mut iter = e.iter();
                                        let e = iter.next().unwrap();
                                        write_alt!(
                                            f,
                                            "{:?}:{}",
                                            "{:?}: {:#}",
                                            e.0,
                                            e.1.display(self.options)
                                        )?;
                                        for (k, v) in iter {
                                            write_alt!(
                                                f,
                                                ",{k:?}:{}",
                                                ", {k:?}: {:#}",
                                                v.display(self.options)
                                            )?;
                                        }
                                        write!(f, "}}")
                                    }
                                };

                            let mut iter = v.iter();
                            fmt(f, iter.next().unwrap())?;
                            for e in iter {
                                write_alt!(f, ",", ", ")?;
                                fmt(f, e)?;
                            }

                            write!(f, "]")?;
                        }
                        BorrowedList::IntArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    BorrowedTag::from(e.as_ref()).display(self.options)
                                )?;
                            }
                        }
                        BorrowedList::LongArray(v) => {
                            let mut iter = v.iter();
                            BorrowedTag::from(iter.next().unwrap().as_ref())
                                .display(self.options)
                                .fmt(f)?;
                            for e in iter {
                                write_alt!(
                                    f,
                                    ",{}",
                                    ", {:#}",
                                    BorrowedTag::from(e.as_ref()).display(self.options)
                                )?;
                            }
                        }
                    }
                }

                write!(f, "]")
            }
            BorrowedTag::Compound(v) => {
                write!(f, "{{")?;
                if !v.is_empty() {
                    let mut iter = v.iter();
                    let first = &iter.next().unwrap();
                    write_alt!(
                        f,
                        "{:?}:{}",
                        "{:?}: {:#}",
                        first.0,
                        first.1.display(self.options)
                    )?;
                    for (k, v) in iter {
                        write_alt!(f, ",{k:?}:{}", ", {k:?}: {:#}", v.display(self.options))?;
                    }
                }
                write!(f, "}}")
            }
            BorrowedTag::IntArray(v) => {
                if self.options.int_arrays {
                    write_alt!(f, "[I;", "[I; ")?;
                    write_iter!(f, v.iter())?;
                    write!(f, "]")
                } else {
                    BorrowedList::from(v).display(self.options).fmt(f)
                }
            }
            BorrowedTag::LongArray(v) => {
                if self.options.long_arrays {
                    write_alt!(f, "[L;", "[L; ")?;
                    write_iter!(f, v.iter())?;
                    write!(f, "]")
                } else {
                    BorrowedList::from(v).display(self.options).fmt(f)
                }
            }
        }
    }
}

impl<'a> Display for SnbtDisplayer<&'a CowTag<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.data {
            CowTag::Owned(owned_tag) => owned_tag.fmt(f),
            CowTag::Borrowed(borrowed_tag) => borrowed_tag.fmt(f),
        }
    }
}

impl Display for SnbtDisplayer<&OwnedList> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            write!(f, "[]")?;
            return Ok(());
        }

        write!(f, "[")?;

        match self.data {
            OwnedList::End(_) => {}
            OwnedList::Byte(v) => {
                write_iter!(f, "{}B", v.iter())?;
            }
            OwnedList::Short(v) => {
                write_iter!(f, "{}S", v.iter())?;
            }
            OwnedList::Int(v) => {
                write_iter!(f, v.iter())?;
            }
            OwnedList::Long(v) => {
                write_iter!(f, "{}L", v.iter())?;
            }
            OwnedList::Float(v) => {
                write_iter!(f, "{}F", v.iter())?;
            }
            OwnedList::Double(v) => {
                write_iter!(f, "{}D", v.iter())?;
            }
            OwnedList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_slice()).display(self.options)
                    )?;
                }
            }
            OwnedList::String(v) => {
                write_iter!(f, "{:?}", v.iter())?;
            }
            OwnedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    write_alt!(f, ",{}", ", {:#}", e.display(self.options))?;
                }
            }
            OwnedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &[(String, OwnedTag)]| match e.len() {
                    0 => write!(f, "{{}}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => {
                        write!(f, "{{")?;
                        let mut iter = e.iter();
                        let e = iter.next().unwrap();
                        write_alt!(f, "{:?}:{}", "{:?}: {:#}", e.0, e.1.display(self.options))?;
                        for (k, v) in iter {
                            write_alt!(f, ",{k:?}:{}", ", {k:?}: {:#}", v.display(self.options))?;
                        }
                        write!(f, "}}")
                    }
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    write_alt!(f, ",", ", ")?;
                    fmt(f, e)?;
                }
            }
            OwnedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_slice()).display(self.options)
                    )?;
                }
            }
            OwnedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_slice())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_slice()).display(self.options)
                    )?;
                }
            }
        }

        write!(f, "]")
    }
}

impl<'a> Display for SnbtDisplayer<BorrowedList<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            write!(f, "[]")?;
            return Ok(());
        }

        write!(f, "[")?;

        match self.data {
            BorrowedList::End(_) => {}
            BorrowedList::Byte(v) => {
                write_iter!(f, "{}B", v.iter())?;
            }
            BorrowedList::Short(v) => {
                write_iter!(f, "{}S", v.iter())?;
            }
            BorrowedList::Int(v) => {
                write_iter!(f, v.iter())?;
            }
            BorrowedList::Long(v) => {
                write_iter!(f, "{}L", v.iter())?;
            }
            BorrowedList::Float(v) => {
                write_iter!(f, "{}F", v.iter())?;
            }
            BorrowedList::Double(v) => {
                write_iter!(f, "{}D", v.iter())?;
            }
            BorrowedList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
            BorrowedList::String(v) => {
                write_iter!(f, "{:?}", v.iter())?;
            }
            BorrowedList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    write_alt!(f, ",{}", ", {:#}", e.display(self.options))?;
                }
            }
            BorrowedList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => write!(f, "{{}}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => {
                        write!(f, "{{")?;
                        let mut iter = e.iter();
                        let e = iter.next().unwrap();
                        write_alt!(f, "{:?}:{}", "{:?}: {:#}", e.0, e.1.display(self.options))?;
                        for (k, v) in iter {
                            write_alt!(f, ",{k:?}:{}", ", {k:?}: {:#}", v.display(self.options))?;
                        }
                        write!(f, "}}")
                    }
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    write_alt!(f, ",", ", ")?;
                    fmt(f, e)?;
                }
            }
            BorrowedList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
            BorrowedList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
        }

        write!(f, "]")
    }
}

impl<'a> Display for SnbtDisplayer<&'a CowList<'a>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.data.is_empty() {
            write!(f, "[]")?;
            return Ok(());
        }

        write!(f, "[")?;

        match self.data {
            CowList::End(_) => {}
            CowList::Byte(v) => {
                write_iter!(f, "{}B", v.iter())?;
            }
            CowList::Short(v) => {
                write_iter!(f, "{}S", v.iter())?;
            }
            CowList::Int(v) => {
                write_iter!(f, v.iter())?;
            }
            CowList::Long(v) => {
                write_iter!(f, "{}L", v.iter())?;
            }
            CowList::Float(v) => {
                write_iter!(f, "{}F", v.iter())?;
            }
            CowList::Double(v) => {
                write_iter!(f, "{}D", v.iter())?;
            }
            CowList::ByteArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
            CowList::String(v) => {
                let mut iter = v.iter();
                write!(f, "{:?}", iter.next().unwrap())?;
                for e in iter {
                    write_alt!(f, ",{:?}", ", {:?}", e)?;
                }
            }
            CowList::List(v) => {
                let mut iter = v.iter();
                iter.next().unwrap().display(self.options).fmt(f)?;
                for e in iter {
                    write_alt!(f, ",{}", ", {:#}", e.display(self.options))?;
                }
            }
            CowList::Compound(v) => {
                let fmt = |f: &mut Formatter<'_>, e: &'a [(Cow<'a, str>, CowTag<'a>)]| match e.len()
                {
                    0 => write!(f, "{{}}"),
                    1 if self.options.heterogeneous_lists && e[0].0.is_empty() => {
                        e[0].1.display(self.options).fmt(f)
                    }
                    _ => {
                        write!(f, "{{")?;
                        let mut iter = e.iter();
                        let e = iter.next().unwrap();
                        write_alt!(f, "{:?}:{}", "{:?}: {:#}", e.0, e.1.display(self.options))?;
                        for (k, v) in iter {
                            write_alt!(f, ",{k:?}:{}", ", {k:?}: {:#}", v.display(self.options))?;
                        }
                        write!(f, "}}")
                    }
                };

                let mut iter = v.iter();
                fmt(f, iter.next().unwrap())?;
                for e in iter {
                    write_alt!(f, ",", ", ")?;
                    fmt(f, e)?;
                }
            }
            CowList::IntArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
            CowList::LongArray(v) => {
                let mut iter = v.iter();
                BorrowedTag::from(iter.next().unwrap().as_ref())
                    .display(self.options)
                    .fmt(f)?;
                for e in iter {
                    write_alt!(
                        f,
                        ",{}",
                        ", {:#}",
                        BorrowedTag::from(e.as_ref()).display(self.options)
                    )?;
                }
            }
        }

        write!(f, "]")
    }
}
