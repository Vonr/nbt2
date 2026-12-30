//! List tags

use std::{borrow::Cow, cmp::Ordering};

use nbt2_java_string::{SmallJavaStr, SmallJavaString};

use crate::{
    BorrowedTag, OwnedTag, TagType,
    nbt::NbtEncodeOptions,
    snbt::{
        SnbtEncodeOptions,
        display::{SnbtDisplayable, SnbtDisplayer},
    },
    tag::{CowTag, mutf8_len, write_mutf8},
    util::write_slice_endianed,
};

macro_rules! match_all {
    ($value:expr, |$ident:ident| $default:expr) => {
        match $value {
            Self::End($ident) => $default,
            Self::Byte($ident) => $default,
            Self::Short($ident) => $default,
            Self::Int($ident) => $default,
            Self::Long($ident) => $default,
            Self::Float($ident) => $default,
            Self::Double($ident) => $default,
            Self::ByteArray($ident) => $default,
            Self::String($ident) => $default,
            Self::List($ident) => $default,
            Self::Compound($ident) => $default,
            Self::IntArray($ident) => $default,
            Self::LongArray($ident) => $default,
        }
    };
}

/// List of owned NBT tags
#[derive(Clone, Debug)]
pub enum OwnedList {
    /// Empty list.
    End(Vec<()>),
    /// List of Bytes.
    Byte(Vec<i8>),
    /// List of Shorts.
    Short(Vec<i16>),
    /// List of Ints.
    Int(Vec<i32>),
    /// List of Longs.
    Long(Vec<i64>),
    /// List of Floats.
    Float(Vec<f32>),
    /// List of Doubles.
    Double(Vec<f64>),
    #[allow(clippy::doc_markdown)]
    /// List of ByteArrays.
    ByteArray(Vec<Vec<i8>>),
    /// List of Strings.
    String(Vec<SmallJavaString>),
    /// List of Lists.
    List(Vec<OwnedList>),
    /// List of Compounds.
    Compound(Vec<Vec<(SmallJavaString, OwnedTag)>>),
    #[allow(clippy::doc_markdown)]
    /// List of IntArrays.
    IntArray(Vec<Vec<i32>>),
    #[allow(clippy::doc_markdown)]
    /// List of LongArrays.
    LongArray(Vec<Vec<i64>>),
}

impl OwnedList {
    /// Returns `true` if the list contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = OwnedList::Byte(vec![]);
    /// assert!(v.is_empty());
    ///
    /// let v = OwnedList::Byte(vec![1]);
    /// assert!(!v.is_empty());
    /// ```
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        match_all!(self, |v| v.is_empty())
    }

    /// Returns the number of elements in the list, also referred to
    /// as its 'length'.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let a = OwnedList::Byte(vec![1, 2, 3]);
    /// assert_eq!(a.len(), 3);
    /// ```
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        match_all!(self, |v| v.len())
    }

    /// Returns the tag type of the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(OwnedList::Byte(vec![]).tag(), TagType::Byte);
    /// assert_eq!(OwnedList::Short(vec![]).tag(), TagType::Short);
    /// assert_eq!(OwnedList::Int(vec![]).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            Self::End(_) => TagType::End,
            Self::Byte(_) => TagType::Byte,
            Self::Short(_) => TagType::Short,
            Self::Int(_) => TagType::Int,
            Self::Long(_) => TagType::Long,
            Self::Float(_) => TagType::Float,
            Self::Double(_) => TagType::Double,
            Self::ByteArray(_) => TagType::ByteArray,
            Self::String(_) => TagType::String,
            Self::List(_) => TagType::List,
            Self::Compound(_) => TagType::Compound,
            Self::IntArray(_) => TagType::IntArray,
            Self::LongArray(_) => TagType::LongArray,
        }
    }

    /// Consumes the list and turns it into a `Vec` of singleton compounds with empty keys.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = OwnedList::Byte(vec![1, 2, 3]).into_heterogeneous();
    /// assert_eq!(&v, &[
    ///     &[("".into(), OwnedTag::Byte(1))],
    ///     &[("".into(), OwnedTag::Byte(2))],
    ///     &[("".into(), OwnedTag::Byte(3))],
    /// ]);
    /// ```
    #[inline]
    pub fn into_heterogeneous(self) -> Vec<Vec<(SmallJavaString, OwnedTag)>> {
        match_all!(self, |v| v
            .into_iter()
            .map(Into::into)
            .map(OwnedTag::wrap)
            .collect())
    }

    /// Writes the list as NBT into a [`std::io::Write`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let list = OwnedList::Short(vec![10, 20, 30]);
    ///
    /// let mut buf = Vec::new();
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&buf, &[
    ///     2, // TagType::Short
    ///     0, 0, 0, 3, // Length = 3, big endian
    ///     0, 10, // Element 1 = 10, big endian
    ///     0, 20, // Element 2 = 20, big endian
    ///     0, 30, // Element 3 = 30, big endian
    /// ]);
    ///
    /// buf.clear();
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5.with_le()).unwrap();
    /// assert_eq!(&buf, &[
    ///     2, // TagType::Short
    ///     3, 0, 0, 0, // Length = 3, little endian
    ///     10, 0, // Element 1 = 10, little endian
    ///     20, 0, // Element 2 = 20, little endian
    ///     30, 0, // Element 3 = 30, little endian
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    pub fn write(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};

        w.write_all(&[self.tag() as u8])?;

        let len = i32::try_from(self.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

        w.write_all(&match options.little_endian {
            true => len.to_le_bytes(),
            false => len.to_be_bytes(),
        })?;

        if !self.is_empty() {
            match self {
                Self::End(_) => {
                    return Err(Error::from(ErrorKind::InvalidData));
                }
                Self::Byte(v) => {
                    w.write_all(bytemuck::cast_slice(v))?;
                }
                Self::Short(v) => {
                    write_slice_endianed(
                        w,
                        v,
                        i16::to_le_bytes,
                        i16::to_be_bytes,
                        options.little_endian,
                    )?;
                }
                Self::Int(v) => {
                    write_slice_endianed(
                        w,
                        v,
                        i32::to_le_bytes,
                        i32::to_be_bytes,
                        options.little_endian,
                    )?;
                }
                Self::Long(v) => {
                    write_slice_endianed(
                        w,
                        v,
                        i64::to_le_bytes,
                        i64::to_be_bytes,
                        options.little_endian,
                    )?;
                }
                Self::Float(v) => {
                    write_slice_endianed(
                        w,
                        v,
                        f32::to_le_bytes,
                        f32::to_be_bytes,
                        options.little_endian,
                    )?;
                }
                Self::Double(v) => {
                    write_slice_endianed(
                        w,
                        v,
                        f64::to_le_bytes,
                        f64::to_be_bytes,
                        options.little_endian,
                    )?;
                }
                Self::ByteArray(v) => {
                    for e in v {
                        BorrowedTag::ByteArray(e.as_slice()).write_untagged(w, options)?;
                    }
                }
                Self::String(v) => {
                    for e in v {
                        write_mutf8(w, options, e.as_java_str())?;
                    }
                }
                Self::List(v) => {
                    for e in v {
                        e.write(w, options)?;
                    }
                }
                Self::Compound(v) => {
                    for c in v {
                        for (k, v) in c {
                            w.write_all(&[v.tag() as u8])?;
                            write_mutf8(w, options, k.as_java_str())?;
                            v.write_untagged(w, options)?;
                        }
                        w.write_all(&[TagType::End as u8])?;
                    }
                }
                Self::IntArray(v) => {
                    for e in v {
                        BorrowedTag::IntArray(e.as_slice()).write_untagged(w, options)?;
                    }
                }
                Self::LongArray(v) => {
                    for e in v {
                        BorrowedTag::LongArray(e.as_slice()).write_untagged(w, options)?;
                    }
                }
            }
        }

        Ok(())
    }

    /// Calculates the serialized size of the list.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let list = OwnedList::Short(vec![10, 20, 30]);
    /// let size = list.serialized_size().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    pub fn serialized_size(&self) -> u64 {
        fn size_of<T>() -> u64 {
            core::mem::size_of::<T>() as u64
        }

        size_of::<TagType>()
            + size_of::<i32>()
            + match self {
                Self::End(_) => 0,
                Self::Byte(v) => v.len() as u64,
                Self::Short(v) => v.len() as u64 * size_of::<i16>(),
                Self::Int(v) => v.len() as u64 * size_of::<i32>(),
                Self::Long(v) => v.len() as u64 * size_of::<i64>(),
                Self::Float(v) => v.len() as u64 * size_of::<f32>(),
                Self::Double(v) => v.len() as u64 * size_of::<f64>(),
                Self::ByteArray(v) => {
                    size_of::<i32>() * v.len() as u64
                        + v.iter().map(|x| x.len() as u64).sum::<u64>()
                }
                Self::String(v) => v
                    .iter()
                    .map(|x| size_of::<i16>() + mutf8_len(x.as_java_str()) as u64)
                    .sum(),
                Self::List(v) => v.iter().map(Self::serialized_size).sum(),
                Self::Compound(v) => v
                    .iter()
                    .map(|c| {
                        c.len() as u64 * (size_of::<TagType>() + size_of::<u16>())
                            + size_of::<TagType>()
                            + c.iter()
                                .map(|(k, v)| {
                                    mutf8_len(k.as_java_str()) as u64 + v.serialized_size_untagged()
                                })
                                .sum::<u64>()
                    })
                    .sum(),
                Self::IntArray(v) => {
                    size_of::<i32>() * v.len() as u64
                        + size_of::<i32>() * v.iter().map(|x| x.len() as u64).sum::<u64>()
                }
                Self::LongArray(v) => {
                    size_of::<i32>() * v.len() as u64
                        + size_of::<i64>() * v.iter().map(|x| x.len() as u64).sum::<u64>()
                }
            }
    }

    /// Push an element into the list.
    ///
    /// Pushing an element into a [`OwnedList::End`] will turn it into a list of that element's type.
    ///
    /// Pushing a non-matching element into any other variant will heterogenize its elements via
    /// [`OwnedTag::wrap`] and turn it into a [`OwnedList::Compound`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use ::nbt2::prelude::*;
    /// let mut list = OwnedList::End(Vec::new());
    /// assert!(list.tag() == TagType::End);
    ///
    /// // This turns the list into a list of bytes.
    /// list.push(OwnedTag::Byte(1));
    /// assert!(list.tag() == TagType::Byte);
    /// assert_eq!(list.len(), 1);
    ///
    /// // This heterogenizes the list.
    /// list.push(OwnedTag::Compound(vec![("key".into(), "value".into())]));
    /// assert!(list.tag() == TagType::Compound);
    /// assert_eq!(list.len(), 2);
    /// ```
    #[inline]
    pub fn push(&mut self, elem: OwnedTag) {
        use OwnedList as L;
        use OwnedTag as E;

        match (self, elem) {
            (L::End(list), E::End) => list.push(()),
            (r @ L::End(_), E::Byte(v)) => *r = OwnedList::Byte(vec![v]),
            (r @ L::End(_), E::Short(v)) => *r = OwnedList::Short(vec![v]),
            (r @ L::End(_), E::Int(v)) => *r = OwnedList::Int(vec![v]),
            (r @ L::End(_), E::Long(v)) => *r = OwnedList::Long(vec![v]),
            (r @ L::End(_), E::Float(v)) => *r = OwnedList::Float(vec![v]),
            (r @ L::End(_), E::Double(v)) => *r = OwnedList::Double(vec![v]),
            (r @ L::End(_), E::ByteArray(v)) => *r = L::ByteArray(vec![v]),
            (r @ L::End(_), E::String(v)) => *r = OwnedList::String(vec![v]),
            (r @ L::End(_), E::List(v)) => *r = OwnedList::List(vec![v]),
            (r @ L::End(_), E::Compound(v)) => *r = L::Compound(vec![v]),
            (r @ L::End(_), E::IntArray(v)) => *r = L::IntArray(vec![v]),
            (r @ L::End(_), E::LongArray(v)) => *r = L::LongArray(vec![v]),
            (L::Byte(list), E::Byte(v)) => list.push(v),
            (L::Short(list), E::Short(v)) => list.push(v),
            (L::Int(list), E::Int(v)) => list.push(v),
            (L::Long(list), E::Long(v)) => list.push(v),
            (L::Float(list), E::Float(v)) => list.push(v),
            (L::Double(list), E::Double(v)) => list.push(v),
            (L::ByteArray(list), E::ByteArray(v)) => list.push(v),
            (L::String(list), E::String(v)) => list.push(v),
            (L::List(list), E::List(v)) => list.push(v),
            (L::Compound(list), E::Compound(v)) => list.push(v),
            (L::IntArray(list), E::IntArray(v)) => list.push(v),
            (L::LongArray(list), E::LongArray(v)) => list.push(v),
            (L::Compound(list), elem) => {
                list.push(elem.wrap());
            }
            (r, elem) => {
                let mut het = core::mem::replace(r, Self::End(Vec::new())).into_heterogeneous();
                het.push(elem.wrap());
                *r = het.into();
            }
        }
    }
}

impl SnbtDisplayable for &OwnedList {
    type Data = Self;

    /// Wraps the list into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = OwnedList::Byte(vec![1, 2, 3]);
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[1B,2B,3B]");
    /// assert_eq!(format!("{display:#}"), "[1B, 2B, 3B]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl From<Vec<()>> for OwnedList {
    fn from(value: Vec<()>) -> Self {
        Self::End(value)
    }
}

macro_rules! impl_owned_froms {
    ($($typ:ty => $variant:ident),+$(,)?) => {
        $(
            impl From<Vec<$typ>> for OwnedList {
                fn from(v: Vec<$typ>) -> Self {
                    Self::$variant(v)
                }
            }
        )*
    };
}

impl_owned_froms! {
    i8 => Byte,
    i16 => Short,
    i32 => Int,
    i64 => Long,
    f32 => Float,
    f64 => Double,
    Vec<i8> => ByteArray,
    SmallJavaString => String,
    OwnedList => List,
    Vec<(SmallJavaString, OwnedTag)> => Compound,
    Vec<i32> => IntArray,
    Vec<i64> => LongArray,
}

/// List of borrowed NBT tags
#[derive(Clone, Copy, Debug)]
pub enum BorrowedList<'a> {
    /// Empty list.
    End(&'a [()]),
    /// List of Bytes.
    Byte(&'a [i8]),
    /// List of Shorts.
    Short(&'a [i16]),
    /// List of Ints.
    Int(&'a [i32]),
    /// List of Longs.
    Long(&'a [i64]),
    /// List of Floats.
    Float(&'a [f32]),
    /// List of Doubles.
    Double(&'a [f64]),
    #[allow(clippy::doc_markdown)]
    /// List of ByteArrays.
    ByteArray(&'a [Cow<'a, [i8]>]),
    /// List of Strings.
    String(&'a [Cow<'a, SmallJavaStr>]),
    /// List of Lists.
    List(&'a [CowList<'a>]),
    /// List of Compounds.
    Compound(&'a [Cow<'a, [(Cow<'a, SmallJavaStr>, CowTag<'a>)]>]),
    #[allow(clippy::doc_markdown)]
    /// List of IntArrays.
    IntArray(&'a [Cow<'a, [i32]>]),
    #[allow(clippy::doc_markdown)]
    /// List of LongArrays.
    LongArray(&'a [Cow<'a, [i64]>]),
}

impl<'a> BorrowedList<'a> {
    /// Returns `true` if the list contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = BorrowedList::Byte(&[]);
    /// assert!(v.is_empty());
    ///
    /// let v = BorrowedList::Byte(&[1]);
    /// assert!(!v.is_empty());
    /// ```
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        match_all!(self, |v| v.is_empty())
    }

    /// Returns the number of elements in the list, also referred to
    /// as its 'length'.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let a = BorrowedList::Byte(&[1, 2, 3]);
    /// assert_eq!(a.len(), 3);
    /// ```
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        match_all!(self, |v| v.len())
    }

    /// Returns a reference to the element at the given index
    /// or `None` if out of bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = BorrowedList::Byte(&[10, 40, 30]);
    /// assert_eq!(v.get(0), Some(10_i8.into()));
    /// assert_eq!(v.get(1), Some(40_i8.into()));
    /// assert_eq!(v.get(2), Some(30_i8.into()));
    /// assert_eq!(v.get(3), None);
    /// ```
    #[must_use]
    pub fn get(&self, index: usize) -> Option<BorrowedTag<'a>> {
        match self {
            Self::End(v) => v.get(index).map(|&e| e.into()),
            Self::Byte(v) => v.get(index).map(|&e| e.into()),
            Self::Short(v) => v.get(index).map(|&e| e.into()),
            Self::Int(v) => v.get(index).map(|&e| e.into()),
            Self::Long(v) => v.get(index).map(|&e| e.into()),
            Self::Float(v) => v.get(index).map(|&e| e.into()),
            Self::Double(v) => v.get(index).map(|&e| e.into()),
            Self::ByteArray(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::String(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::List(v) => v.get(index).map(|v| v.as_borrowed().into()),
            Self::Compound(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::IntArray(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::LongArray(v) => v.get(index).map(|v| v.as_ref().into()),
        }
    }

    /// Returns an iterator over the list.
    ///
    /// The iterator yields all items from start to end.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let x = BorrowedList::Byte(&[1, 2, 4]);
    /// let mut iterator = x.iter();
    ///
    /// assert_eq!(iterator.next(), Some(1_i8.into()));
    /// assert_eq!(iterator.next(), Some(2_i8.into()));
    /// assert_eq!(iterator.next(), Some(4_i8.into()));
    /// assert_eq!(iterator.next(), None);
    /// ```
    #[must_use]
    #[inline]
    pub fn iter(self) -> BorrowedListIter<'a> {
        BorrowedListIter {
            list: self,
            index: 0,
        }
    }

    /// Returns the tag type of the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(BorrowedList::Byte(&[]).tag(), TagType::Byte);
    /// assert_eq!(BorrowedList::Short(&[]).tag(), TagType::Short);
    /// assert_eq!(BorrowedList::Int(&[]).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            Self::End(_) => TagType::End,
            Self::Byte(_) => TagType::Byte,
            Self::Short(_) => TagType::Short,
            Self::Int(_) => TagType::Int,
            Self::Long(_) => TagType::Long,
            Self::Float(_) => TagType::Float,
            Self::Double(_) => TagType::Double,
            Self::ByteArray(_) => TagType::ByteArray,
            Self::String(_) => TagType::String,
            Self::List(_) => TagType::List,
            Self::Compound(_) => TagType::Compound,
            Self::IntArray(_) => TagType::IntArray,
            Self::LongArray(_) => TagType::LongArray,
        }
    }

    /// Extracts the owned data.
    ///
    /// Clones the data if it is not already owned.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(
    ///     BorrowedList::Byte(&[1, 2, 3]).to_owned(),
    ///     OwnedList::Byte(vec![1, 2, 3]),
    /// );
    /// ```
    #[must_use]
    pub fn to_owned(&self) -> OwnedList {
        match self {
            Self::End(v) => OwnedList::End(v.to_vec()),
            Self::Byte(v) => OwnedList::Byte(v.to_vec()),
            Self::Short(v) => OwnedList::Short(v.to_vec()),
            Self::Int(v) => OwnedList::Int(v.to_vec()),
            Self::Long(v) => OwnedList::Long(v.to_vec()),
            Self::Float(v) => OwnedList::Float(v.to_vec()),
            Self::Double(v) => OwnedList::Double(v.to_vec()),
            Self::ByteArray(v) => v.iter().map(|e| e.to_vec()).collect(),
            Self::String(v) => v.iter().map(|s| s.clone().into_owned()).collect(),
            Self::List(v) => v.iter().map(|e| e.clone().into_owned()).collect(),
            Self::Compound(v) => v
                .iter()
                .map(|e| {
                    e.iter()
                        .map(|(k, v)| (k.clone().into_owned(), v.clone().into_owned()))
                        .collect::<Vec<_>>()
                })
                .collect(),
            Self::IntArray(v) => v.iter().map(|e| e.to_vec()).collect(),
            Self::LongArray(v) => v.iter().map(|e| e.to_vec()).collect(),
        }
    }

    /// Writes the list as NBT into a [`std::io::Write`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let list = BorrowedList::Short(&[10, 20, 30]);
    ///
    /// let mut buf = Vec::new();
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&buf, &[
    ///     2, // TagType::Short
    ///     0, 0, 0, 3, // Length = 3, big endian
    ///     0, 10, // Element 1 = 10, big endian
    ///     0, 20, // Element 2 = 20, big endian
    ///     0, 30, // Element 3 = 30, big endian
    /// ]);
    ///
    /// buf.clear();
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5.with_le()).unwrap();
    /// assert_eq!(&buf, &[
    ///     2, // TagType::Short
    ///     3, 0, 0, 0, // Length = 3, little endian
    ///     10, 0, // Element 1 = 10, little endian
    ///     20, 0, // Element 2 = 20, little endian
    ///     30, 0, // Element 3 = 30, little endian
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    pub fn write(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};

        w.write_all(&[self.tag() as u8])?;

        let len = i32::try_from(self.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

        w.write_all(&match options.little_endian {
            true => len.to_le_bytes(),
            false => len.to_be_bytes(),
        })?;

        for e in *self {
            e.write_untagged(w, options)?;
        }

        Ok(())
    }

    /// Calculates the serialized size of the list.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let list = BorrowedList::Short(&[10, 20, 30]);
    /// let size = list.serialized_size().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// list.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    pub fn serialized_size(&self) -> u64 {
        core::mem::size_of::<TagType>() as u64
            + core::mem::size_of::<i32>() as u64
            + self
                .iter()
                .map(|e| e.serialized_size_untagged())
                .sum::<u64>()
    }
}

impl SnbtDisplayable for BorrowedList<'_> {
    type Data = Self;

    /// Wraps the list into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = BorrowedList::Byte(&[1, 2, 3]);
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[1B,2B,3B]");
    /// assert_eq!(format!("{display:#}"), "[1B, 2B, 3B]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl<'a> IntoIterator for BorrowedList<'a> {
    type Item = BorrowedTag<'a>;

    type IntoIter = BorrowedListIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The iterator for [`BorrowedList`].
///
/// Created by calling [`BorrowedList::iter`]
///
/// # Examples
///
/// ```
/// use ::nbt2::prelude::*;
///
/// let x = BorrowedList::Byte(&[1, 2, 4]);
/// let mut iterator = x.iter();
///
/// assert_eq!(iterator.next(), Some(1_i8.into()));
/// assert_eq!(iterator.next(), Some(2_i8.into()));
/// assert_eq!(iterator.next(), Some(4_i8.into()));
/// assert_eq!(iterator.next(), None);
/// ```
pub struct BorrowedListIter<'a> {
    list: BorrowedList<'a>,
    index: usize,
}

impl<'a> Iterator for BorrowedListIter<'a> {
    type Item = BorrowedTag<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.list.get(self.index);
        if item.is_some() {
            self.index += 1;
        }

        item
    }
}

impl<'a> From<&'a [()]> for BorrowedList<'a> {
    fn from(value: &'a [()]) -> Self {
        Self::End(value)
    }
}

macro_rules! impl_borrowed_froms {
    ($($typ:ty => $variant:ident),+$(,)?) => {
        $(
            impl<'a> From<&'a [$typ]> for BorrowedList<'a> {
                fn from(v: &'a [$typ]) -> Self {
                    Self::$variant(v)
                }
            }
        )*
    };
}

impl_borrowed_froms! {
    i8 => Byte,
    i16 => Short,
    i32 => Int,
    i64 => Long,
    f32 => Float,
    f64 => Double,
    Cow<'a, [i8]> => ByteArray,
    Cow<'a, SmallJavaStr> => String,
    Cow<'a, [(Cow<'a, SmallJavaStr>, CowTag<'a>)]> => Compound,
    CowList<'a> => List,
    Cow<'a, [i32]> => IntArray,
    Cow<'a, [i64]> => LongArray,
}

/// List of owned or borrowed NBT tags
#[derive(Clone, Debug)]
pub enum CowList<'a> {
    /// Empty list.
    End(Cow<'a, [()]>),
    /// List of Bytes.
    Byte(Cow<'a, [i8]>),
    /// List of Shorts.
    Short(Cow<'a, [i16]>),
    /// List of Ints.
    Int(Cow<'a, [i32]>),
    /// List of Longs.
    Long(Cow<'a, [i64]>),
    /// List of Floats.
    Float(Cow<'a, [f32]>),
    /// List of Doubles.
    Double(Cow<'a, [f64]>),
    #[allow(clippy::doc_markdown)]
    /// List of ByteArrays.
    ByteArray(Cow<'a, [Cow<'a, [i8]>]>),
    /// List of Strings.
    String(Cow<'a, [Cow<'a, SmallJavaStr>]>),
    /// List of Lists.
    List(Cow<'a, [CowList<'a>]>),
    /// List of Compounds.
    Compound(Cow<'a, [Cow<'a, [(Cow<'a, SmallJavaStr>, CowTag<'a>)]>]>),
    #[allow(clippy::doc_markdown)]
    /// List of IntArrays.
    IntArray(Cow<'a, [Cow<'a, [i32]>]>),
    #[allow(clippy::doc_markdown)]
    /// List of LongArrays.
    LongArray(Cow<'a, [Cow<'a, [i64]>]>),
}

impl<'a> CowList<'a> {
    /// Returns `true` if the list contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = CowList::Byte((&[]).into());
    /// assert!(v.is_empty());
    ///
    /// let v = CowList::Byte((&[1]).into());
    /// assert!(!v.is_empty());
    /// ```
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        match_all!(self, |v| v.is_empty())
    }

    /// Returns the number of elements in the list, also referred to
    /// as its 'length'.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let a = CowList::Byte((&[1, 2, 3]).into());
    /// assert_eq!(a.len(), 3);
    /// ```
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        match_all!(self, |v| v.len())
    }

    /// Borrows the contents of the list as a [`BorrowedList`]
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let slice = &[1, 2, 3];
    /// assert_eq!(
    ///     CowList::Byte(slice.into()).as_borrowed(),
    ///     BorrowedList::Byte(slice)
    /// );
    /// ```
    #[must_use]
    #[inline]
    pub fn as_borrowed(&'a self) -> BorrowedList<'a> {
        match self {
            Self::End(v) => BorrowedList::End(v),
            Self::Byte(v) => BorrowedList::Byte(v),
            Self::Short(v) => BorrowedList::Short(v),
            Self::Int(v) => BorrowedList::Int(v),
            Self::Long(v) => BorrowedList::Long(v),
            Self::Float(v) => BorrowedList::Float(v),
            Self::Double(v) => BorrowedList::Double(v),
            Self::ByteArray(v) => BorrowedList::ByteArray(v),
            Self::String(v) => BorrowedList::String(v),
            Self::List(v) => BorrowedList::List(v),
            Self::Compound(v) => BorrowedList::Compound(v),
            Self::IntArray(v) => BorrowedList::IntArray(v),
            Self::LongArray(v) => BorrowedList::LongArray(v),
        }
    }

    /// Returns a reference to the element at the given index
    /// or `None` if out of bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = CowList::Byte((&[10, 40, 30]).into());
    /// assert_eq!(v.get(0), Some(10_i8.into()));
    /// assert_eq!(v.get(1), Some(40_i8.into()));
    /// assert_eq!(v.get(2), Some(30_i8.into()));
    /// assert_eq!(v.get(3), None);
    /// ```
    #[must_use]
    pub fn get(&'a self, index: usize) -> Option<BorrowedTag<'a>> {
        match self {
            Self::End(v) => v.get(index).map(|&e| e.into()),
            Self::Byte(v) => v.get(index).map(|&e| e.into()),
            Self::Short(v) => v.get(index).map(|&e| e.into()),
            Self::Int(v) => v.get(index).map(|&e| e.into()),
            Self::Long(v) => v.get(index).map(|&e| e.into()),
            Self::Float(v) => v.get(index).map(|&e| e.into()),
            Self::Double(v) => v.get(index).map(|&e| e.into()),
            Self::ByteArray(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::String(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::List(v) => v.get(index).map(|v| v.as_borrowed().into()),
            Self::Compound(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::IntArray(v) => v.get(index).map(|v| v.as_ref().into()),
            Self::LongArray(v) => v.get(index).map(|v| v.as_ref().into()),
        }
    }

    /// Returns the tag type of the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(CowList::Byte((&[]).into()).tag(), TagType::Byte);
    /// assert_eq!(CowList::Short((&[]).into()).tag(), TagType::Short);
    /// assert_eq!(CowList::Int((&[]).into()).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            Self::End(_) => TagType::End,
            Self::Byte(_) => TagType::Byte,
            Self::Short(_) => TagType::Short,
            Self::Int(_) => TagType::Int,
            Self::Long(_) => TagType::Long,
            Self::Float(_) => TagType::Float,
            Self::Double(_) => TagType::Double,
            Self::ByteArray(_) => TagType::ByteArray,
            Self::String(_) => TagType::String,
            Self::List(_) => TagType::List,
            Self::Compound(_) => TagType::Compound,
            Self::IntArray(_) => TagType::IntArray,
            Self::LongArray(_) => TagType::LongArray,
        }
    }

    /// Extracts the owned data.
    ///
    /// Clones the data if it is not already owned.
    ///
    /// # Examples
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = OwnedList::Byte(vec![1, 2, 3]);
    /// assert_eq!(
    ///     CowList::Byte(vec![1, 2, 3].into()).into_owned(),
    ///     v,
    /// );
    ///
    /// assert_eq!(
    ///     CowList::Byte((&[1, 2, 3]).into()).into_owned(),
    ///     v
    /// );
    /// ```
    #[must_use]
    pub fn into_owned(self) -> OwnedList {
        match self {
            Self::End(v) => OwnedList::End(v.into_owned()),
            Self::Byte(v) => OwnedList::Byte(v.into_owned()),
            Self::Short(v) => OwnedList::Short(v.into_owned()),
            Self::Int(v) => OwnedList::Int(v.into_owned()),
            Self::Long(v) => OwnedList::Long(v.into_owned()),
            Self::Float(v) => OwnedList::Float(v.into_owned()),
            Self::Double(v) => OwnedList::Double(v.into_owned()),
            Self::ByteArray(v) => v.into_owned().into_iter().map(Cow::into_owned).collect(),
            Self::String(v) => v.into_owned().into_iter().map(Cow::into_owned).collect(),
            Self::List(v) => v
                .into_owned()
                .into_iter()
                .map(CowList::into_owned)
                .collect(),
            Self::Compound(v) => v
                .into_owned()
                .into_iter()
                .map(|e| {
                    e.into_owned()
                        .into_iter()
                        .map(|(k, v)| (k.into_owned(), v.into_owned()))
                        .collect::<Vec<_>>()
                })
                .collect(),
            Self::IntArray(v) => v.into_owned().into_iter().map(Cow::into_owned).collect(),
            Self::LongArray(v) => v.into_owned().into_iter().map(Cow::into_owned).collect(),
        }
    }
}

impl<'a> SnbtDisplayable for &'a CowList<'a> {
    type Data = Self;

    /// Wraps the list into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = CowList::Byte((&[1, 2, 3]).into());
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[1B,2B,3B]");
    /// assert_eq!(format!("{display:#}"), "[1B, 2B, 3B]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl<'a> From<CowList<'a>> for CowTag<'a> {
    fn from(value: CowList<'a>) -> Self {
        match value {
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
            CowList::ByteArray(Cow::Owned(v)) => {
                OwnedTag::List(v.into_iter().map(Cow::into_owned).collect()).into()
            }
            CowList::String(Cow::Owned(v)) => {
                OwnedTag::List(v.into_iter().map(Cow::into_owned).collect()).into()
            }
            CowList::List(Cow::Owned(v)) => {
                OwnedTag::List(v.into_iter().map(CowList::into_owned).collect()).into()
            }
            CowList::Compound(Cow::Owned(v)) => OwnedTag::List(
                v.into_iter()
                    .map(|e| {
                        e.into_owned()
                            .into_iter()
                            .map(|(k, v)| (k.into_owned(), v.into_owned()))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            )
            .into(),
            CowList::IntArray(Cow::Owned(v)) => {
                OwnedTag::List(v.into_iter().map(Cow::into_owned).collect()).into()
            }
            CowList::LongArray(Cow::Owned(v)) => {
                OwnedTag::List(v.into_iter().map(Cow::into_owned).collect()).into()
            }
        }
    }
}

impl<'a> From<&'a [()]> for CowList<'a> {
    fn from(value: &'a [()]) -> Self {
        Self::End(Cow::Borrowed(value))
    }
}

impl From<Vec<()>> for CowList<'_> {
    fn from(value: Vec<()>) -> Self {
        Self::End(Cow::Owned(value))
    }
}

macro_rules! impl_cow_froms {
    ($($typ:ty => $variant:ident),+$(,)?) => {
        $(
            impl<'a> From<&'a [$typ]> for CowList<'a> {
                fn from(v: &'a [$typ]) -> Self {
                    Self::$variant(v.into())
                }
            }
        )*
    };
}

impl_cow_froms! {
    i8 => Byte,
    i16 => Short,
    i32 => Int,
    i64 => Long,
    f32 => Float,
    f64 => Double,
    Cow<'a, [i8]> => ByteArray,
    Cow<'a, SmallJavaStr> => String,
    Cow<'a, [(Cow<'a, SmallJavaStr>, CowTag<'a>)]> => Compound,
    CowList<'a> => List,
    Cow<'a, [i32]> => IntArray,
    Cow<'a, [i64]> => LongArray,
}

impl PartialEq<OwnedList> for BorrowedList<'_> {
    fn eq(&self, other: &OwnedList) -> bool {
        use BorrowedList as A;
        use OwnedList as B;
        match (self, other) {
            (A::End(a), B::End(b)) => a == b,
            (A::Byte(a), B::Byte(b)) => a == b,
            (A::Short(a), B::Short(b)) => a == b,
            (A::Int(a), B::Int(b)) => a == b,
            (A::Long(a), B::Long(b)) => a == b,
            (A::Float(a), B::Float(b)) => a == b,
            (A::Double(a), B::Double(b)) => a == b,
            (A::ByteArray(a), B::ByteArray(b)) => a == b,
            (A::String(a), B::String(b)) => a == b,
            (A::List(a), B::List(b)) => a == b,
            (A::Compound(a), B::Compound(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b.iter()).all(|(c, d)| {
                        c.len() == d.len()
                            && c.iter()
                                .zip(d.iter())
                                .all(|((ck, cv), (dk, dv))| **ck == **dk && cv == dv)
                    })
            }
            (A::IntArray(a), B::IntArray(b)) => a == b,
            (A::LongArray(a), B::LongArray(b)) => a == b,
            _ => false,
        }
    }
}

impl PartialEq<BorrowedList<'_>> for OwnedList {
    fn eq(&self, other: &BorrowedList<'_>) -> bool {
        PartialEq::eq(other, self)
    }
}

impl PartialEq<OwnedList> for CowList<'_> {
    fn eq(&self, other: &OwnedList) -> bool {
        use CowList as A;
        use OwnedList as B;
        match (self, other) {
            (A::End(a), B::End(b)) => a == b,
            (A::Byte(a), B::Byte(b)) => a == b,
            (A::Short(a), B::Short(b)) => a == b,
            (A::Int(a), B::Int(b)) => a == b,
            (A::Long(a), B::Long(b)) => a == b,
            (A::Float(a), B::Float(b)) => a == b,
            (A::Double(a), B::Double(b)) => a == b,
            (A::ByteArray(a), B::ByteArray(b)) => a == b,
            (A::String(a), B::String(b)) => a == b,
            (A::List(a), B::List(b)) => a == b,
            (A::Compound(a), B::Compound(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b.iter()).all(|(c, d)| {
                        c.len() == d.len()
                            && c.iter()
                                .zip(d.iter())
                                .all(|((ck, cv), (dk, dv))| **ck == **dk && cv == dv)
                    })
            }
            (A::IntArray(a), B::IntArray(b)) => a == b,
            (A::LongArray(a), B::LongArray(b)) => a == b,
            _ => false,
        }
    }
}

impl PartialEq<CowList<'_>> for OwnedList {
    fn eq(&self, other: &CowList<'_>) -> bool {
        PartialEq::eq(other, self)
    }
}

impl<'a> PartialEq<BorrowedList<'a>> for CowList<'a> {
    fn eq(&self, other: &BorrowedList<'a>) -> bool {
        use BorrowedList as B;
        use CowList as A;
        match (self, other) {
            (A::End(a), B::End(b)) => a == b,
            (A::Byte(a), B::Byte(b)) => a == b,
            (A::Short(a), B::Short(b)) => a == b,
            (A::Int(a), B::Int(b)) => a == b,
            (A::Long(a), B::Long(b)) => a == b,
            (A::Float(a), B::Float(b)) => a == b,
            (A::Double(a), B::Double(b)) => a == b,
            (A::ByteArray(a), B::ByteArray(b)) => a == b,
            (A::String(a), B::String(b)) => a == b,
            (A::List(a), B::List(b)) => a == b,
            (A::Compound(a), B::Compound(b)) => a == b,
            (A::IntArray(a), B::IntArray(b)) => a == b,
            (A::LongArray(a), B::LongArray(b)) => a == b,
            _ => false,
        }
    }
}

impl<'a> PartialEq<CowList<'a>> for BorrowedList<'a> {
    fn eq(&self, other: &CowList<'a>) -> bool {
        PartialEq::eq(other, self)
    }
}

impl PartialOrd for OwnedList {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::End(a), Self::End(b)) => Some(a.cmp(b)),
            (Self::Byte(a), Self::Byte(b)) => Some(a.cmp(b)),
            (Self::Short(a), Self::Short(b)) => Some(a.cmp(b)),
            (Self::Int(a), Self::Int(b)) => Some(a.cmp(b)),
            (Self::Long(a), Self::Long(b)) => Some(a.cmp(b)),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Self::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Self::ByteArray(b)) => Some(a.cmp(b)),
            (Self::String(a), Self::String(b)) => Some(a.cmp(b)),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Compound(a), Self::Compound(b)) => a.partial_cmp(b),
            (Self::IntArray(a), Self::IntArray(b)) => Some(a.cmp(b)),
            (Self::LongArray(a), Self::LongArray(b)) => Some(a.cmp(b)),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl PartialOrd for BorrowedList<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::End(a), Self::End(b)) => Some(a.cmp(b)),
            (Self::Byte(a), Self::Byte(b)) => Some(a.cmp(b)),
            (Self::Short(a), Self::Short(b)) => Some(a.cmp(b)),
            (Self::Int(a), Self::Int(b)) => Some(a.cmp(b)),
            (Self::Long(a), Self::Long(b)) => Some(a.cmp(b)),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Self::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Self::ByteArray(b)) => Some(a.cmp(b)),
            (Self::String(a), Self::String(b)) => Some(a.cmp(b)),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Compound(a), Self::Compound(b)) => a.partial_cmp(b),
            (Self::IntArray(a), Self::IntArray(b)) => Some(a.cmp(b)),
            (Self::LongArray(a), Self::LongArray(b)) => Some(a.cmp(b)),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl PartialOrd for CowList<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::End(a), Self::End(b)) => Some(a.cmp(b)),
            (Self::Byte(a), Self::Byte(b)) => Some(a.cmp(b)),
            (Self::Short(a), Self::Short(b)) => Some(a.cmp(b)),
            (Self::Int(a), Self::Int(b)) => Some(a.cmp(b)),
            (Self::Long(a), Self::Long(b)) => Some(a.cmp(b)),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Self::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Self::ByteArray(b)) => Some(a.cmp(b)),
            (Self::String(a), Self::String(b)) => Some(a.cmp(b)),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Compound(a), Self::Compound(b)) => a.partial_cmp(b),
            (Self::IntArray(a), Self::IntArray(b)) => Some(a.cmp(b)),
            (Self::LongArray(a), Self::LongArray(b)) => Some(a.cmp(b)),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl PartialOrd<OwnedList> for BorrowedList<'_> {
    fn partial_cmp(&self, other: &OwnedList) -> Option<Ordering> {
        use OwnedList as Rhs;

        match (self, other) {
            (Self::End(a), Rhs::End(b)) => Some(a.cmp(&b.as_slice())),
            (Self::Byte(a), Rhs::Byte(b)) => Some(a.cmp(&b.as_slice())),
            (Self::Short(a), Rhs::Short(b)) => Some(a.cmp(&b.as_slice())),
            (Self::Int(a), Rhs::Int(b)) => Some(a.cmp(&b.as_slice())),
            (Self::Long(a), Rhs::Long(b)) => Some(a.cmp(&b.as_slice())),
            (Self::Float(a), Rhs::Float(b)) => a.partial_cmp(&b.as_slice()),
            (Self::Double(a), Rhs::Double(b)) => a.partial_cmp(&b.as_slice()),
            (Self::ByteArray(a), Rhs::ByteArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            (Self::String(a), Rhs::String(b)) => {
                Some(self.len().cmp(&other.len()).then_with(|| {
                    a.iter()
                        .map(Cow::as_ref)
                        .cmp(b.iter().map(SmallJavaString::as_java_str))
                }))
            }
            (Self::List(a), Rhs::List(b)) => Some(
                a.iter()
                    .partial_cmp(b.iter())
                    .unwrap_or(self.len().cmp(&other.len())),
            ),
            (Self::Compound(a), Rhs::Compound(b)) => {
                let len_ord = a.len().cmp(&b.len());
                if len_ord.is_ne() {
                    return Some(len_ord);
                }

                for (a, b) in a.iter().zip(b.iter()) {
                    let len_ord = a.len().cmp(&b.len());
                    if len_ord.is_ne() {
                        return Some(len_ord);
                    }

                    for (a, b) in a.iter().zip(b.iter()) {
                        let key_ord = Ord::cmp(&*a.0, b.0.as_java_str());
                        if key_ord.is_ne() {
                            return Some(key_ord);
                        }

                        let value_ord = a.1.partial_cmp(&b.1);
                        if let Some(value_ord) = value_ord
                            && value_ord.is_ne()
                        {
                            return Some(value_ord);
                        }
                    }
                }

                Some(Ordering::Equal)
            }
            (Self::IntArray(a), Rhs::IntArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            (Self::LongArray(a), Rhs::LongArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl PartialOrd<BorrowedList<'_>> for OwnedList {
    fn partial_cmp(&self, other: &BorrowedList<'_>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl PartialOrd<OwnedList> for CowList<'_> {
    fn partial_cmp(&self, other: &OwnedList) -> Option<Ordering> {
        use OwnedList as Rhs;

        match (self, other) {
            (Self::End(a), Rhs::End(b)) => Some(Ord::cmp(&**a, b.as_slice())),
            (Self::Byte(a), Rhs::Byte(b)) => Some(Ord::cmp(&**a, b.as_slice())),
            (Self::Short(a), Rhs::Short(b)) => Some(Ord::cmp(&**a, b.as_slice())),
            (Self::Int(a), Rhs::Int(b)) => Some(Ord::cmp(&**a, b.as_slice())),
            (Self::Long(a), Rhs::Long(b)) => Some(Ord::cmp(&**a, b.as_slice())),
            (Self::Float(a), Rhs::Float(b)) => PartialOrd::partial_cmp(&**a, b.as_slice()),
            (Self::Double(a), Rhs::Double(b)) => PartialOrd::partial_cmp(&**a, b.as_slice()),
            (Self::ByteArray(a), Rhs::ByteArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            (Self::String(a), Rhs::String(b)) => {
                Some(self.len().cmp(&other.len()).then_with(|| {
                    a.iter()
                        .map(Cow::as_ref)
                        .cmp(b.iter().map(SmallJavaString::as_java_str))
                }))
            }
            (Self::List(a), Rhs::List(b)) => Some(
                a.iter()
                    .partial_cmp(b.iter())
                    .unwrap_or(self.len().cmp(&other.len())),
            ),
            (Self::Compound(a), Rhs::Compound(b)) => {
                let len_ord = a.len().cmp(&b.len());
                if len_ord.is_ne() {
                    return Some(len_ord);
                }

                for (a, b) in a.iter().zip(b.iter()) {
                    let len_ord = a.len().cmp(&b.len());
                    if len_ord.is_ne() {
                        return Some(len_ord);
                    }

                    for (a, b) in a.iter().zip(b.iter()) {
                        let key_ord = Ord::cmp(&*a.0, b.0.as_java_str());
                        if key_ord.is_ne() {
                            return Some(key_ord);
                        }

                        let value_ord = a.1.partial_cmp(&b.1);
                        if let Some(value_ord) = value_ord
                            && value_ord.is_ne()
                        {
                            return Some(value_ord);
                        }
                    }
                }

                Some(Ordering::Equal)
            }
            (Self::IntArray(a), Rhs::IntArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            (Self::LongArray(a), Rhs::LongArray(b)) => Some(
                self.len()
                    .cmp(&other.len())
                    .then_with(|| a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))),
            ),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl PartialOrd<CowList<'_>> for OwnedList {
    fn partial_cmp(&self, other: &CowList<'_>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl<'a> PartialOrd<BorrowedList<'a>> for CowList<'a> {
    fn partial_cmp(&self, other: &BorrowedList<'a>) -> Option<Ordering> {
        use BorrowedList as Rhs;

        match (self, other) {
            (Self::End(a), Rhs::End(b)) => Some(Ord::cmp(&**a, b)),
            (Self::Byte(a), Rhs::Byte(b)) => Some(Ord::cmp(&**a, b)),
            (Self::Short(a), Rhs::Short(b)) => Some(Ord::cmp(&**a, b)),
            (Self::Int(a), Rhs::Int(b)) => Some(Ord::cmp(&**a, b)),
            (Self::Long(a), Rhs::Long(b)) => Some(Ord::cmp(&**a, b)),
            (Self::Float(a), Rhs::Float(b)) => PartialOrd::partial_cmp(&**a, b),
            (Self::Double(a), Rhs::Double(b)) => PartialOrd::partial_cmp(&**a, b),
            (Self::ByteArray(a), Rhs::ByteArray(b)) => Some(Ord::cmp(&**a, &**b)),
            (Self::String(a), Rhs::String(b)) => Some(Ord::cmp(&**a, &**b)),
            (Self::List(a), Rhs::List(b)) => PartialOrd::partial_cmp(&**a, &**b),
            (Self::Compound(a), Rhs::Compound(b)) => {
                let len_ord = a.len().cmp(&b.len());
                if len_ord.is_ne() {
                    return Some(len_ord);
                }

                for (a, b) in a.iter().zip(b.iter()) {
                    let len_ord = a.len().cmp(&b.len());
                    if len_ord.is_ne() {
                        return Some(len_ord);
                    }

                    for (a, b) in a.iter().zip(b.iter()) {
                        let key_ord = Ord::cmp(&*a.0, &*b.0);
                        if key_ord.is_ne() {
                            return Some(key_ord);
                        }

                        let value_ord = a.1.partial_cmp(&b.1);
                        if let Some(value_ord) = value_ord
                            && value_ord.is_ne()
                        {
                            return Some(value_ord);
                        }
                    }
                }

                Some(Ordering::Equal)
            }
            (Self::IntArray(a), Rhs::IntArray(b)) => Some(Ord::cmp(&**a, &**b)),
            (Self::LongArray(a), Rhs::LongArray(b)) => Some(Ord::cmp(&**a, &**b)),
            _ => Some(
                self.tag()
                    .cmp(&other.tag())
                    .then(self.len().cmp(&other.len())),
            ),
        }
    }
}

impl<'a> PartialOrd<CowList<'a>> for BorrowedList<'a> {
    fn partial_cmp(&self, other: &CowList<'a>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl<E> FromIterator<E> for OwnedList
where
    Self: From<Vec<E>>,
{
    fn from_iter<I: IntoIterator<Item = E>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<E>>())
    }
}

impl FromIterator<OwnedTag> for OwnedList {
    fn from_iter<I: IntoIterator<Item = OwnedTag>>(iter: I) -> Self {
        let mut elements: OwnedList = OwnedList::End(Vec::new());

        for elem in iter {
            elements.push(elem);
        }

        elements
    }
}

#[cfg(feature = "arbitrary")]
mod arbitrary_impl {
    use std::cell::Cell;

    use arbitrary::Arbitrary;
    use arbitrary::Unstructured;
    use nbt2_java_string::SmallJavaString;

    use crate::OwnedList;
    use crate::OwnedTag;

    thread_local! {
        static RECURSIVE_COUNT: Cell<u32> = const {
            Cell::new(0)
        };
    }

    impl<'arbitrary> arbitrary::Arbitrary<'arbitrary> for OwnedList {
        fn arbitrary(u: &mut arbitrary::Unstructured<'arbitrary>) -> arbitrary::Result<Self> {
            fn get_f32s(u: &mut Unstructured) -> arbitrary::Result<Vec<f32>> {
                let mut v: Vec<f32> = Arbitrary::arbitrary(u)?;
                for e in &mut v {
                    while !e.is_finite() {
                        *e = Arbitrary::arbitrary(u)?;
                    }
                }

                Ok(v)
            }

            fn get_f64s(u: &mut Unstructured) -> arbitrary::Result<Vec<f64>> {
                let mut v: Vec<f64> = Arbitrary::arbitrary(u)?;
                for e in &mut v {
                    while !e.is_finite() {
                        *e = Arbitrary::arbitrary(u)?;
                    }
                }

                Ok(v)
            }

            fn get_java_string(u: &mut Unstructured) -> arbitrary::Result<SmallJavaString> {
                loop {
                    let v: Vec<u8> = Arbitrary::arbitrary(u)?;
                    if let Ok(s) = SmallJavaString::from_modified_utf8(v.into()) {
                        return Ok(s);
                    }
                }
            }

            fn get_strings(u: &mut Unstructured) -> arbitrary::Result<Vec<SmallJavaString>> {
                let mut strings = Vec::new();

                for _ in 0..u.arbitrary_len::<String>()? {
                    strings.push(get_java_string(u)?);
                }

                Ok(strings)
            }

            fn get_compound(
                u: &mut Unstructured,
            ) -> arbitrary::Result<Vec<(SmallJavaString, OwnedTag)>> {
                let mut compound = Vec::new();

                for _ in 0..u.arbitrary_len::<(String, OwnedTag)>()? {
                    let k = get_java_string(u)?;
                    if k.is_empty() {
                        continue;
                    }

                    let v = OwnedTag::arbitrary(u)?;
                    compound.push((k, v));
                }

                Ok(compound)
            }

            fn get_compounds(
                u: &mut Unstructured,
            ) -> arbitrary::Result<Vec<Vec<(SmallJavaString, OwnedTag)>>> {
                let mut compounds = Vec::new();

                for _ in 0..u.arbitrary_len::<Vec<(String, OwnedTag)>>()? {
                    let compound = get_compound(u)?;
                    compounds.push(compound);
                }

                Ok(compounds)
            }

            arbitrary::details::with_recursive_count(u, &RECURSIVE_COUNT, |u| {
                Ok(
                    match (u64::from(<u32 as arbitrary::Arbitrary>::arbitrary(u)?) * 12u64) >> 32 {
                        0u64 => OwnedList::Byte(Arbitrary::arbitrary(u)?),
                        1u64 => OwnedList::Short(Arbitrary::arbitrary(u)?),
                        2u64 => OwnedList::Int(Arbitrary::arbitrary(u)?),
                        3u64 => OwnedList::Long(Arbitrary::arbitrary(u)?),
                        4u64 => OwnedList::Float(get_f32s(u)?),
                        5u64 => OwnedList::Double(get_f64s(u)?),
                        6u64 => OwnedList::ByteArray(Arbitrary::arbitrary(u)?),
                        7u64 => OwnedList::String(get_strings(u)?),
                        8u64 => OwnedList::List(Arbitrary::arbitrary(u)?),
                        9u64 => OwnedList::Compound(get_compounds(u)?),
                        10u64 => OwnedList::IntArray(Arbitrary::arbitrary(u)?),
                        11u64 => OwnedList::LongArray(Arbitrary::arbitrary(u)?),
                        _ => unreachable!(),
                    },
                )
            })
        }
    }
}

impl PartialEq for OwnedList {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::End(l), Self::End(r)) => l == r,
            (Self::Byte(l), Self::Byte(r)) => l == r,
            (Self::Short(l), Self::Short(r)) => l == r,
            (Self::Int(l), Self::Int(r)) => l == r,
            (Self::Long(l), Self::Long(r)) => l == r,
            (Self::Float(l), Self::Float(r)) => l == r,
            (Self::Double(l), Self::Double(r)) => l == r,
            (Self::ByteArray(l), Self::ByteArray(r)) => l == r,
            (Self::String(l), Self::String(r)) => l == r,
            (Self::List(l), Self::List(r)) => l == r,
            (Self::Compound(l), Self::Compound(r)) => l == r,
            (Self::IntArray(l), Self::IntArray(r)) => l == r,
            (Self::LongArray(l), Self::LongArray(r)) => l == r,
            _ => self.is_empty() && other.is_empty(),
        }
    }
}

impl PartialEq for BorrowedList<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::End(l), Self::End(r)) => l == r,
            (Self::Byte(l), Self::Byte(r)) => l == r,
            (Self::Short(l), Self::Short(r)) => l == r,
            (Self::Int(l), Self::Int(r)) => l == r,
            (Self::Long(l), Self::Long(r)) => l == r,
            (Self::Float(l), Self::Float(r)) => l == r,
            (Self::Double(l), Self::Double(r)) => l == r,
            (Self::ByteArray(l), Self::ByteArray(r)) => l == r,
            (Self::String(l), Self::String(r)) => l == r,
            (Self::List(l), Self::List(r)) => l == r,
            (Self::Compound(l), Self::Compound(r)) => l == r,
            (Self::IntArray(l), Self::IntArray(r)) => l == r,
            (Self::LongArray(l), Self::LongArray(r)) => l == r,
            _ => self.is_empty() && other.is_empty(),
        }
    }
}

impl PartialEq for CowList<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::End(l), Self::End(r)) => l == r,
            (Self::Byte(l), Self::Byte(r)) => l == r,
            (Self::Short(l), Self::Short(r)) => l == r,
            (Self::Int(l), Self::Int(r)) => l == r,
            (Self::Long(l), Self::Long(r)) => l == r,
            (Self::Float(l), Self::Float(r)) => l == r,
            (Self::Double(l), Self::Double(r)) => l == r,
            (Self::ByteArray(l), Self::ByteArray(r)) => l == r,
            (Self::String(l), Self::String(r)) => l == r,
            (Self::List(l), Self::List(r)) => l == r,
            (Self::Compound(l), Self::Compound(r)) => l == r,
            (Self::IntArray(l), Self::IntArray(r)) => l == r,
            (Self::LongArray(l), Self::LongArray(r)) => l == r,
            _ => self.is_empty() && other.is_empty(),
        }
    }
}
