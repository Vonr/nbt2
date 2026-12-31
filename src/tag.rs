//! NBT tags and types.

use std::{borrow::Cow, cmp::Ordering, fmt::Display};

use nbt2_java_string::{JavaStr, SmallJavaStr, SmallJavaString};

use crate::{
    list::{BorrowedList, OwnedList},
    nbt::{NbtDecodeOptions, NbtEncodeOptions},
    snbt::{
        SnbtEncodeOptions,
        display::{SnbtDisplayable, SnbtDisplayer},
    },
    util::write_slice_endianed,
};

/// Represents the type of an NBT tag
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum TagType {
    /// Tag type for End.
    End = 0,
    /// Tag type for Byte.
    Byte = 1,
    /// Tag type for Short.
    Short = 2,
    /// Tag type for Int.
    Int = 3,
    /// Tag type for Long.
    Long = 4,
    /// Tag type for Float.
    Float = 5,
    /// Tag type for Double.
    Double = 6,
    #[allow(clippy::doc_markdown)]
    /// Tag type for ByteArray.
    ByteArray = 7,
    /// Tag type for String.
    String = 8,
    /// Tag type for List.
    List = 9,
    /// Tag type for Compound.
    Compound = 10,
    #[allow(clippy::doc_markdown)]
    /// Tag type for IntArray.
    IntArray = 11,
    #[allow(clippy::doc_markdown)]
    /// Tag type for LongArray.
    LongArray = 12,
}

impl TagType {
    /// Attempt to convert a [`u8`] to a [`TagType`] while respecting [`NbtDecodeOptions`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    /// use ::nbt2::tag::InvalidTagError;
    ///
    /// assert_eq!(
    ///     TagType::try_from_options(TagType::IntArray as u8, NbtDecodeOptions::JAVA_1_21_5),
    ///     Ok(TagType::IntArray)
    /// );
    ///
    /// // Java 1.0.0 does not support int arrays.
    /// assert_eq!(
    ///     TagType::try_from_options(TagType::IntArray as u8, NbtDecodeOptions::JAVA_1_0_0),
    ///     Err(InvalidTagError(TagType::IntArray as u8))
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`InvalidTagError`] if the value is not a valid NBT tag type or the corresponding
    /// NBT tag type is not enabled in `options`.
    #[inline]
    pub fn try_from_options(value: u8, options: NbtDecodeOptions) -> Result<Self, InvalidTagError> {
        let tag = Self::try_from(value)?;

        match tag {
            Self::IntArray if !options.int_arrays => Err(InvalidTagError(value)),
            Self::LongArray if !options.long_arrays => Err(InvalidTagError(value)),
            _ => Ok(tag),
        }
    }
}

/// The error type for attempting to convert something to a non-existent or invalid tag type
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidTagError(pub u8);

impl Display for InvalidTagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid tag: {}", self.0)
    }
}

impl std::error::Error for InvalidTagError {}

impl TryFrom<u8> for TagType {
    type Error = InvalidTagError;

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            x if x == Self::End as _ => Self::End,
            x if x == Self::Byte as _ => Self::Byte,
            x if x == Self::Short as _ => Self::Short,
            x if x == Self::Int as _ => Self::Int,
            x if x == Self::Long as _ => Self::Long,
            x if x == Self::Float as _ => Self::Float,
            x if x == Self::Double as _ => Self::Double,
            x if x == Self::ByteArray as _ => Self::ByteArray,
            x if x == Self::String as _ => Self::String,
            x if x == Self::List as _ => Self::List,
            x if x == Self::Compound as _ => Self::Compound,
            x if x == Self::IntArray as _ => Self::IntArray,
            x if x == Self::LongArray as _ => Self::LongArray,
            x => return Err(InvalidTagError(x)),
        })
    }
}

impl<I, E> winnow::Parser<I, TagType, E> for TagType
where
    I: winnow::stream::Stream<Token = u8>
        + winnow::stream::StreamIsPartial
        + winnow::stream::Compare<u8>,
    E: winnow::error::ParserError<I>,
{
    #[inline]
    fn parse_next(&mut self, input: &mut I) -> winnow::Result<TagType, E> {
        (*self as u8).value(*self).parse_next(input)
    }
}

/// Owned NBT tag
#[derive(Clone, Debug)]
pub enum OwnedTag {
    /// End tag.
    End,
    /// Byte tag.
    Byte(i8),
    /// Short tag.
    Short(i16),
    /// Int tag.
    Int(i32),
    /// Long tag.
    Long(i64),
    /// Float tag.
    Float(f32),
    /// Double tag.
    Double(f64),
    #[allow(clippy::doc_markdown)]
    /// ByteArray tag.
    ByteArray(Vec<i8>),
    /// String tag.
    String(SmallJavaString),
    /// List tag.
    List(OwnedList),
    /// Compound tag.
    Compound(Vec<(SmallJavaString, OwnedTag)>),
    #[allow(clippy::doc_markdown)]
    /// IntArray tag.
    IntArray(Vec<i32>),
    #[allow(clippy::doc_markdown)]
    /// LongArray tag.
    LongArray(Vec<i64>),
}

impl OwnedTag {
    /// Returns the tag type of the tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(OwnedTag::Byte(10).tag(), TagType::Byte);
    /// assert_eq!(OwnedTag::Short(20).tag(), TagType::Short);
    /// assert_eq!(OwnedTag::Int(30).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            Self::End => TagType::End,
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

    /// Wraps this tag into a single-element [`Vec<SmallJavaString, OwnedTag>`].
    ///
    /// # Examples
    /// ```
    /// # use ::nbt2::prelude::*;
    /// let tag = owned_tag!([B; 1, 2, 3]);
    /// let wrapped = tag.clone().wrap();
    ///
    /// assert_eq!(wrapped, vec![("".into(), tag)]);
    /// ```
    #[must_use]
    #[inline]
    pub fn wrap(self) -> Vec<(SmallJavaString, OwnedTag)> {
        match self {
            Self::Compound(compound) => compound,
            _ => vec![(SmallJavaString::new(), self)],
        }
    }

    /// Writes the tag as NBT into a [`std::io::Write`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = OwnedTag::IntArray(vec![
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let serialized_size = tag.serialized_size();
    /// let mut vec = Vec::with_capacity(serialized_size as usize);
    ///
    /// tag.write(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     TagType::IntArray as u8,
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// assert_eq!(vec.len() as u64, serialized_size);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    #[inline]
    pub fn write(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        w.write_all(&[self.tag() as u8])?;
        self.write_untagged(w, options)
    }

    /// Writes the tag as NBT into a [`std::io::Write`] without its tag type.
    ///
    /// # Examples
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = OwnedTag::IntArray(vec![
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let serialized_size = tag.serialized_size_untagged();
    /// let mut vec = Vec::with_capacity(serialized_size as usize);
    ///
    /// tag.write_untagged(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// assert_eq!(vec.len() as u64, serialized_size);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    pub fn write_untagged(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};

        match self {
            Self::End => Ok(()),
            Self::Byte(v) => w.write_all(&[v.cast_unsigned()]),
            Self::Short(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Int(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Long(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Float(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Double(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::ByteArray(v) => {
                let len =
                    i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                w.write_all(&match options.little_endian {
                    true => len.to_le_bytes(),
                    false => len.to_be_bytes(),
                })?;

                w.write_all(bytemuck::cast_slice(v))
            }
            Self::String(v) => write_mutf8(w, options, v.as_java_str()),
            Self::List(v) => v.write(w, options),
            Self::Compound(v) => {
                for (k, v) in v {
                    w.write_all(&[v.tag() as u8])?;
                    write_mutf8(w, options, k.as_java_str())?;
                    v.write_untagged(w, options)?;
                }

                w.write_all(&[TagType::End as u8])
            }
            Self::IntArray(v) => {
                if options.int_arrays {
                    let len =
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                    w.write_all(&match options.little_endian {
                        true => len.to_le_bytes(),
                        false => len.to_be_bytes(),
                    })?;

                    write_slice_endianed(
                        w,
                        v,
                        i32::to_le_bytes,
                        i32::to_be_bytes,
                        options.little_endian,
                    )
                } else {
                    BorrowedList::Int(v).write(w, options)
                }
            }
            Self::LongArray(v) => {
                if options.long_arrays {
                    let len =
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                    w.write_all(&match options.little_endian {
                        true => len.to_le_bytes(),
                        false => len.to_be_bytes(),
                    })?;

                    write_slice_endianed(
                        w,
                        v,
                        i64::to_le_bytes,
                        i64::to_be_bytes,
                        options.little_endian,
                    )
                } else {
                    BorrowedList::Long(v).write(w, options)
                }
            }
        }
    }

    /// Calculates the serialized size of the tag.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = OwnedTag::IntArray(vec![10, 20, 30]);
    /// let size = tag.serialized_size().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    #[inline]
    pub fn serialized_size(&self) -> u64 {
        core::mem::size_of::<TagType>() as u64 + self.serialized_size_untagged()
    }

    /// Calculates the serialized size of the tag without its tag type.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = OwnedTag::IntArray(vec![10, 20, 30]);
    /// let size = tag.serialized_size_untagged().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write_untagged(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    pub fn serialized_size_untagged(&self) -> u64 {
        fn size_of<T>() -> u64 {
            core::mem::size_of::<T>() as u64
        }

        match self {
            Self::End => 0,
            Self::Byte(_) => size_of::<i8>(),
            Self::Short(_) => size_of::<i16>(),
            Self::Int(_) => size_of::<i32>(),
            Self::Long(_) => size_of::<i64>(),
            Self::Float(_) => size_of::<f32>(),
            Self::Double(_) => size_of::<f64>(),
            Self::ByteArray(v) => size_of::<i32>() + v.len() as u64,
            Self::String(v) => size_of::<u16>() + mutf8_len(v.as_java_str()) as u64,
            Self::List(v) => v.serialized_size(),
            Self::Compound(v) => {
                v.len() as u64 * (size_of::<TagType>() + size_of::<u16>())
                    + size_of::<TagType>()
                    + v.iter()
                        .map(|(k, v)| {
                            mutf8_len(k.as_java_str()) as u64 + v.serialized_size_untagged()
                        })
                        .sum::<u64>()
            }
            Self::IntArray(v) => size_of::<i32>() + v.len() as u64 * size_of::<i32>(),
            Self::LongArray(v) => size_of::<i32>() + v.len() as u64 * size_of::<i64>(),
        }
    }
}

/// Borrowed NBT tag
#[derive(Clone, Copy, Debug)]
pub enum BorrowedTag<'a> {
    /// End tag.
    End,
    /// Byte tag.
    Byte(i8),
    /// Short tag.
    Short(i16),
    /// Int tag.
    Int(i32),
    /// Long tag.
    Long(i64),
    /// Float tag.
    Float(f32),
    /// Double tag.
    Double(f64),
    #[allow(clippy::doc_markdown)]
    /// ByteArray tag.
    ByteArray(&'a [i8]),
    /// String tag.
    String(&'a SmallJavaStr),
    /// List tag.
    List(BorrowedList<'a>),
    /// Compound tag.
    Compound(&'a [(Cow<'a, SmallJavaStr>, CowTag<'a>)]),
    #[allow(clippy::doc_markdown)]
    /// IntArray tag.
    IntArray(&'a [i32]),
    #[allow(clippy::doc_markdown)]
    /// LongArray tag.
    LongArray(&'a [i64]),
}

impl BorrowedTag<'_> {
    /// Returns the tag type of the tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(BorrowedTag::Byte(10).tag(), TagType::Byte);
    /// assert_eq!(BorrowedTag::Short(20).tag(), TagType::Short);
    /// assert_eq!(BorrowedTag::Int(30).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            Self::End => TagType::End,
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

    /// Clones the tag into an [`OwnedTag`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(
    ///     BorrowedTag::ByteArray(&[1, 2, 3]).to_owned(),
    ///     OwnedTag::ByteArray(vec![1, 2, 3]),
    /// );
    /// ```
    #[must_use]
    #[inline]
    pub fn to_owned(&self) -> OwnedTag {
        match self {
            Self::End => OwnedTag::End,
            Self::Byte(v) => OwnedTag::Byte(*v),
            Self::Short(v) => OwnedTag::Short(*v),
            Self::Int(v) => OwnedTag::Int(*v),
            Self::Long(v) => OwnedTag::Long(*v),
            Self::Float(v) => OwnedTag::Float(*v),
            Self::Double(v) => OwnedTag::Double(*v),
            Self::ByteArray(v) => OwnedTag::ByteArray(v.to_vec()),
            Self::String(v) => OwnedTag::String((*v).to_owned()),
            Self::List(v) => OwnedTag::List(v.to_owned()),
            Self::Compound(v) => v
                .iter()
                .map(|(k, v)| (k.clone().into_owned(), v.clone().into_owned()))
                .collect(),
            Self::IntArray(v) => OwnedTag::IntArray(v.to_vec()),
            Self::LongArray(v) => OwnedTag::LongArray(v.to_vec()),
        }
    }

    /// Writes the tag as NBT into a [`std::io::Write`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let mut vec = Vec::new();
    ///
    /// tag.write(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     TagType::IntArray as u8,
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    #[inline]
    pub fn write(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        w.write_all(&[self.tag() as u8])?;
        self.write_untagged(w, options)
    }

    /// Writes the tag as NBT into a [`std::io::Write`] without its tag type.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let mut vec = Vec::new();
    ///
    /// tag.write_untagged(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    pub fn write_untagged(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};

        match self {
            Self::End => Ok(()),
            Self::Byte(v) => w.write_all(&[v.cast_unsigned()]),
            Self::Short(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Int(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Long(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Float(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::Double(v) => w.write_all(&match options.little_endian {
                true => v.to_le_bytes(),
                false => v.to_be_bytes(),
            }),
            Self::ByteArray(v) => {
                let len =
                    i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                w.write_all(&match options.little_endian {
                    true => len.to_le_bytes(),
                    false => len.to_be_bytes(),
                })?;

                w.write_all(bytemuck::cast_slice(v))
            }
            Self::String(v) => write_mutf8(w, options, v),
            Self::List(v) => v.write(w, options),
            Self::Compound(v) => {
                for (k, v) in *v {
                    w.write_all(&[v.tag() as u8])?;
                    write_mutf8(w, options, k)?;
                    v.write_untagged(w, options)?;
                }

                w.write_all(&[TagType::End as u8])
            }
            Self::IntArray(v) => {
                if options.int_arrays {
                    let len =
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                    w.write_all(&match options.little_endian {
                        true => len.to_le_bytes(),
                        false => len.to_be_bytes(),
                    })?;

                    write_slice_endianed(
                        w,
                        v,
                        i32::to_le_bytes,
                        i32::to_be_bytes,
                        options.little_endian,
                    )
                } else {
                    BorrowedList::Int(v).write(w, options)
                }
            }
            Self::LongArray(v) => {
                if options.long_arrays {
                    let len =
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?;

                    w.write_all(&match options.little_endian {
                        true => len.to_le_bytes(),
                        false => len.to_be_bytes(),
                    })?;

                    write_slice_endianed(
                        w,
                        v,
                        i64::to_le_bytes,
                        i64::to_be_bytes,
                        options.little_endian,
                    )
                } else {
                    BorrowedList::Long(v).write(w, options)
                }
            }
        }
    }

    /// Calculates the serialized size of the tag.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[10, 20, 30]);
    /// let size = tag.serialized_size().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    #[inline]
    pub fn serialized_size(&self) -> u64 {
        core::mem::size_of::<TagType>() as u64 + self.serialized_size_untagged()
    }

    /// Calculates the serialized size of the tag without its tag type.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[10, 20, 30]);
    /// let size = tag.serialized_size_untagged().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write_untagged(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    pub fn serialized_size_untagged(&self) -> u64 {
        fn size_of<T>() -> u64 {
            core::mem::size_of::<T>() as u64
        }

        match self {
            Self::End => 0,
            Self::Byte(_) => size_of::<i8>(),
            Self::Short(_) => size_of::<i16>(),
            Self::Int(_) => size_of::<i32>(),
            Self::Long(_) => size_of::<i64>(),
            Self::Float(_) => size_of::<f32>(),
            Self::Double(_) => size_of::<f64>(),
            Self::ByteArray(v) => size_of::<i32>() + v.len() as u64,
            Self::String(v) => size_of::<u16>() + mutf8_len(v) as u64,
            Self::List(v) => v.serialized_size(),
            Self::Compound(v) => {
                v.len() as u64 * (size_of::<TagType>() + size_of::<u16>())
                    + size_of::<TagType>()
                    + v.iter()
                        .map(|(k, v)| mutf8_len(k) as u64 + v.serialized_size_untagged())
                        .sum::<u64>()
            }
            Self::IntArray(v) => size_of::<i32>() + v.len() as u64 * size_of::<i32>(),
            Self::LongArray(v) => size_of::<i32>() + v.len() as u64 * size_of::<i64>(),
        }
    }
}

/// Owned or borrowed NBT tag
#[derive(Clone, Debug)]
pub enum CowTag<'a> {
    /// Owned tag.
    Owned(OwnedTag),
    /// Borrowed tag.
    Borrowed(BorrowedTag<'a>),
}

impl CowTag<'_> {
    /// Extracts the owned data into an [`OwnedTag`].
    ///
    /// Clones the data if it is not already owned.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(
    ///     CowTag::from(BorrowedTag::ByteArray(&[1, 2, 3])).into_owned(),
    ///     OwnedTag::ByteArray(vec![1, 2, 3]),
    /// );
    /// ```
    #[must_use]
    #[inline]
    pub fn into_owned(self) -> OwnedTag {
        match self {
            CowTag::Owned(v) => v,
            CowTag::Borrowed(v) => v.to_owned(),
        }
    }

    /// Returns the tag type of the tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// assert_eq!(CowTag::from(OwnedTag::Byte(10)).tag(), TagType::Byte);
    /// assert_eq!(CowTag::from(OwnedTag::Short(20)).tag(), TagType::Short);
    /// assert_eq!(CowTag::from(OwnedTag::Int(30)).tag(), TagType::Int);
    /// ```
    #[must_use]
    #[inline]
    pub fn tag(&self) -> TagType {
        match self {
            CowTag::Owned(v) => v.tag(),
            CowTag::Borrowed(v) => v.tag(),
        }
    }

    /// Writes the tag as NBT into a [`std::io::Write`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let tag = CowTag::from(tag);
    /// let mut vec = Vec::new();
    ///
    /// tag.write(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     TagType::IntArray as u8,
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    #[inline]
    pub fn write(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        match self {
            CowTag::Owned(v) => v.write(w, options),
            CowTag::Borrowed(v) => v.write(w, options),
        }
    }

    /// Writes the tag as NBT into a [`std::io::Write`] without its tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[
    ///     i32::from_be_bytes([1, 2, 3, 4]),
    ///     i32::from_be_bytes([2, 3, 4, 5]),
    ///     i32::from_be_bytes([3, 4, 5, 6]),
    /// ]);
    /// let tag = CowTag::from(tag);
    /// let mut vec = Vec::new();
    ///
    /// tag.write_untagged(&mut vec, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(&vec, &[
    ///     0, 0, 0, 3, // length
    ///     1, 2, 3, 4, // element 1
    ///     2, 3, 4, 5, // element 2
    ///     3, 4, 5, 6, // element 3
    /// ]);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an [`std::io::Error`] if the writer returns an error while this tag is being written
    /// to it.
    #[inline]
    pub fn write_untagged(
        &self,
        w: &mut impl std::io::Write,
        options: NbtEncodeOptions,
    ) -> std::io::Result<()> {
        match self {
            CowTag::Owned(v) => v.write_untagged(w, options),
            CowTag::Borrowed(v) => v.write_untagged(w, options),
        }
    }

    /// Calculates the serialized size of the tag.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[10, 20, 30]);
    /// let tag = CowTag::from(tag);
    /// let size = tag.serialized_size().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    #[inline]
    pub fn serialized_size(&self) -> u64 {
        match self {
            CowTag::Owned(v) => v.serialized_size(),
            CowTag::Borrowed(v) => v.serialized_size(),
        }
    }

    /// Calculates the serialized size of the tag without its tag type.
    ///
    /// Iterates through lists and compounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let tag = BorrowedTag::IntArray(&[10, 20, 30]);
    /// let tag = CowTag::from(tag);
    /// let size = tag.serialized_size_untagged().try_into().unwrap();
    /// let mut buf = Vec::with_capacity(size);
    ///
    /// tag.write_untagged(&mut buf, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    /// assert_eq!(buf.len(), size);
    /// assert_eq!(buf.capacity(), size);
    /// ```
    #[must_use]
    #[inline]
    pub fn serialized_size_untagged(&self) -> u64 {
        match self {
            CowTag::Owned(v) => v.serialized_size_untagged(),
            CowTag::Borrowed(v) => v.serialized_size_untagged(),
        }
    }
}

impl From<OwnedTag> for CowTag<'_> {
    fn from(value: OwnedTag) -> Self {
        Self::Owned(value)
    }
}

impl<'a> From<BorrowedTag<'a>> for CowTag<'a> {
    fn from(value: BorrowedTag<'a>) -> Self {
        Self::Borrowed(value)
    }
}

macro_rules! impl_owned_froms {
    ($($typ:ty => $variant:ident),+$(,)?) => {
        $(
            impl From<$typ> for OwnedTag {
                fn from(v: $typ) -> Self {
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
    Vec<i32> => IntArray,
    Vec<i64> => LongArray,
}

impl From<&SmallJavaStr> for OwnedTag {
    fn from(value: &SmallJavaStr) -> Self {
        OwnedTag::String(value.to_owned())
    }
}

impl From<&str> for OwnedTag {
    fn from(value: &str) -> Self {
        OwnedTag::String(value.into())
    }
}

impl From<String> for OwnedTag {
    fn from(value: String) -> Self {
        OwnedTag::String(value.into())
    }
}

impl From<Vec<(SmallJavaString, OwnedTag)>> for OwnedTag {
    fn from(value: Vec<(SmallJavaString, OwnedTag)>) -> Self {
        Self::Compound(value)
    }
}

impl From<()> for OwnedTag {
    fn from((): ()) -> Self {
        Self::End
    }
}

macro_rules! impl_borrowed_froms {
    ($($typ:ty => $variant:ident),+$(,)?) => {
        $(
            impl<'a> From<$typ> for BorrowedTag<'a> where $typ: 'a {
                fn from(v: $typ) -> Self {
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
    &'a [i8] => ByteArray,
    &'a SmallJavaStr => String,
    &'a [(Cow<'a, SmallJavaStr>, CowTag<'a>)] => Compound,
    BorrowedList<'a> => List,
    &'a [i32] => IntArray,
    &'a [i64] => LongArray,
}

impl From<()> for BorrowedTag<'_> {
    fn from((): ()) -> Self {
        Self::End
    }
}

impl From<()> for CowTag<'_> {
    fn from((): ()) -> Self {
        Self::Owned(OwnedTag::End)
    }
}

impl<'a> From<&'a str> for BorrowedTag<'a> {
    fn from(value: &'a str) -> Self {
        Self::String(value.into())
    }
}

impl<'a> From<&'a str> for CowTag<'a> {
    fn from(value: &'a str) -> Self {
        Self::Borrowed(BorrowedTag::String(value.into()))
    }
}

impl PartialEq for OwnedTag {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Byte(l), Self::Byte(r)) => l == r,
            (Self::Short(l), Self::Short(r)) => l == r,
            (Self::Int(l), Self::Int(r)) => l == r,
            (Self::Long(l), Self::Long(r)) => l == r,
            (Self::Float(l), Self::Float(r)) => l == r,
            (Self::Double(l), Self::Double(r)) => l == r,
            (Self::ByteArray(l), Self::ByteArray(r)) => l == r,
            (Self::String(l), Self::String(r)) => l == r,
            (Self::List(l), Self::List(r)) => l == r,
            (Self::Compound(l), Self::Compound(r)) => {
                l.len() == r.len()
                    && (l.len() <= 8
                        || l.iter().map(|e| e.0.len()).sum::<usize>()
                            == r.iter().map(|e| e.0.len()).sum::<usize>())
                    && l.iter()
                        .all(|(lk, lv)| r.iter().any(|(rk, rv)| lk == rk && lv == rv))
            }
            (Self::IntArray(l), Self::IntArray(r)) => l == r,
            (Self::LongArray(l), Self::LongArray(r)) => l == r,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl PartialEq for BorrowedTag<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::End, Self::End) => true,
            (Self::Byte(l), Self::Byte(r)) => l == r,
            (Self::Short(l), Self::Short(r)) => l == r,
            (Self::Int(l), Self::Int(r)) => l == r,
            (Self::Long(l), Self::Long(r)) => l == r,
            (Self::Float(l), Self::Float(r)) => l == r,
            (Self::Double(l), Self::Double(r)) => l == r,
            (Self::ByteArray(l), Self::ByteArray(r)) => l == r,
            (Self::String(l), Self::String(r)) => l == r,
            (Self::List(l), Self::List(r)) => l == r,
            (Self::Compound(l), Self::Compound(r)) => {
                l.len() == r.len()
                    && (l.len() <= 8
                        || l.iter().map(|e| e.0.len()).sum::<usize>()
                            == r.iter().map(|e| e.0.len()).sum::<usize>())
                    && l.iter()
                        .all(|(lk, lv)| r.iter().any(|(rk, rv)| lk == rk && lv == rv))
            }
            (Self::IntArray(l), Self::IntArray(r)) => l == r,
            (Self::LongArray(l), Self::LongArray(r)) => l == r,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl PartialEq<OwnedTag> for BorrowedTag<'_> {
    fn eq(&self, other: &OwnedTag) -> bool {
        use OwnedTag as Rhs;

        match (self, other) {
            (Self::End, Rhs::End) => true,
            (Self::Byte(l), Rhs::Byte(r)) => l == r,
            (Self::Short(l), Rhs::Short(r)) => l == r,
            (Self::Int(l), Rhs::Int(r)) => l == r,
            (Self::Long(l), Rhs::Long(r)) => l == r,
            (Self::Float(l), Rhs::Float(r)) => l == r,
            (Self::Double(l), Rhs::Double(r)) => l == r,
            (Self::ByteArray(l), Rhs::ByteArray(r)) => l == r,
            (Self::String(l), Rhs::String(r)) => **l == **r,
            (Self::List(l), Rhs::List(r)) => l == r,
            (Self::Compound(l), Rhs::Compound(r)) => {
                l.len() == r.len()
                    && (l.len() <= 8
                        || l.iter().map(|e| e.0.len()).sum::<usize>()
                            == r.iter().map(|e| e.0.len()).sum::<usize>())
                    && l.iter()
                        .all(|(lk, lv)| r.iter().any(|(rk, rv)| lk == rk && lv == rv))
            }
            (Self::IntArray(l), Rhs::IntArray(r)) => l == r,
            (Self::LongArray(l), Rhs::LongArray(r)) => l == r,
            _ => false,
        }
    }
}

impl PartialEq<BorrowedTag<'_>> for OwnedTag {
    fn eq(&self, other: &BorrowedTag<'_>) -> bool {
        PartialEq::eq(other, self)
    }
}

impl PartialEq<CowTag<'_>> for OwnedTag {
    fn eq(&self, other: &CowTag<'_>) -> bool {
        match other {
            CowTag::Owned(v) => self == v,
            CowTag::Borrowed(v) => self == v,
        }
    }
}

impl PartialEq<OwnedTag> for CowTag<'_> {
    fn eq(&self, other: &OwnedTag) -> bool {
        PartialEq::eq(other, self)
    }
}

impl<'a> PartialEq<CowTag<'a>> for BorrowedTag<'a> {
    fn eq(&self, other: &CowTag<'a>) -> bool {
        match other {
            CowTag::Owned(v) => self == v,
            CowTag::Borrowed(v) => self == v,
        }
    }
}

impl<'a> PartialEq<BorrowedTag<'a>> for CowTag<'a> {
    fn eq(&self, other: &BorrowedTag<'a>) -> bool {
        PartialEq::eq(other, self)
    }
}

impl PartialEq for CowTag<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Owned(a), Self::Owned(b)) => a == b,
            (Self::Owned(a), Self::Borrowed(b)) => a == b,
            (Self::Borrowed(a), Self::Owned(b)) => a == b,
            (Self::Borrowed(a), Self::Borrowed(b)) => a == b,
        }
    }
}

impl PartialOrd for OwnedTag {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::End, Self::End) => Some(Ordering::Equal),
            (Self::Byte(a), Self::Byte(b)) => a.partial_cmp(b),
            (Self::Short(a), Self::Short(b)) => a.partial_cmp(b),
            (Self::Int(a), Self::Int(b)) => a.partial_cmp(b),
            (Self::Long(a), Self::Long(b)) => a.partial_cmp(b),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Self::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Self::ByteArray(b)) => a.partial_cmp(b),
            (Self::String(a), Self::String(b)) => a.partial_cmp(b),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Compound(a), Self::Compound(b)) => a.partial_cmp(b),
            (Self::IntArray(a), Self::IntArray(b)) => a.partial_cmp(b),
            (Self::LongArray(a), Self::LongArray(b)) => a.partial_cmp(b),
            _ => Some(self.tag().cmp(&other.tag())),
        }
    }
}

impl<'a> PartialOrd<BorrowedTag<'a>> for BorrowedTag<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::End, Self::End) => Some(Ordering::Equal),
            (Self::Byte(a), Self::Byte(b)) => a.partial_cmp(b),
            (Self::Short(a), Self::Short(b)) => a.partial_cmp(b),
            (Self::Int(a), Self::Int(b)) => a.partial_cmp(b),
            (Self::Long(a), Self::Long(b)) => a.partial_cmp(b),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Self::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Self::ByteArray(b)) => a.partial_cmp(b),
            (Self::String(a), Self::String(b)) => a.partial_cmp(b),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Compound(a), Self::Compound(b)) => a.partial_cmp(b),
            (Self::IntArray(a), Self::IntArray(b)) => a.partial_cmp(b),
            (Self::LongArray(a), Self::LongArray(b)) => a.partial_cmp(b),
            _ => Some(self.tag().cmp(&other.tag())),
        }
    }
}

impl PartialOrd for CowTag<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (CowTag::Owned(a), CowTag::Owned(b)) => a.partial_cmp(b),
            (CowTag::Owned(a), CowTag::Borrowed(b)) => a.partial_cmp(b),
            (CowTag::Borrowed(a), CowTag::Owned(b)) => a.partial_cmp(b),
            (CowTag::Borrowed(a), CowTag::Borrowed(b)) => a.partial_cmp(b),
        }
    }
}

impl PartialOrd<OwnedTag> for BorrowedTag<'_> {
    fn partial_cmp(&self, other: &OwnedTag) -> Option<Ordering> {
        use OwnedTag as Rhs;

        match (self, other) {
            (Self::End, Rhs::End) => Some(Ordering::Equal),
            (Self::Byte(a), Rhs::Byte(b)) => a.partial_cmp(b),
            (Self::Short(a), Rhs::Short(b)) => a.partial_cmp(b),
            (Self::Int(a), Rhs::Int(b)) => a.partial_cmp(b),
            (Self::Long(a), Rhs::Long(b)) => a.partial_cmp(b),
            (Self::Float(a), Rhs::Float(b)) => a.partial_cmp(b),
            (Self::Double(a), Rhs::Double(b)) => a.partial_cmp(b),
            (Self::ByteArray(a), Rhs::ByteArray(b)) => a.partial_cmp(&b.as_slice()),
            (Self::String(a), Rhs::String(b)) => a.partial_cmp(&b.as_java_str()),
            (Self::List(a), Rhs::List(b)) => {
                let meta_ord = a.len().cmp(&b.len()).then(a.tag().cmp(&b.tag()));
                if meta_ord.is_ne() {
                    return Some(meta_ord);
                }

                match (a, b) {
                    (BorrowedList::End(a), OwnedList::End(b)) => Some(a.len().cmp(&b.len())),
                    (BorrowedList::Byte(a), OwnedList::Byte(b)) => Some(a.cmp(&b.as_slice())),
                    (BorrowedList::Short(a), OwnedList::Short(b)) => Some(a.cmp(&b.as_slice())),
                    (BorrowedList::Int(a), OwnedList::Int(b)) => Some(a.cmp(&b.as_slice())),
                    (BorrowedList::Long(a), OwnedList::Long(b)) => Some(a.cmp(&b.as_slice())),
                    (BorrowedList::Float(a), OwnedList::Float(b)) => a.partial_cmp(&b.as_slice()),
                    (BorrowedList::Double(a), OwnedList::Double(b)) => a.partial_cmp(&b.as_slice()),
                    (BorrowedList::ByteArray(a), OwnedList::ByteArray(b)) => {
                        Some(a.len().cmp(&b.len()).then_with(|| {
                            a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))
                        }))
                    }
                    (BorrowedList::String(a), OwnedList::String(b)) => {
                        Some(a.len().cmp(&b.len()).then_with(|| {
                            a.iter()
                                .map(Cow::as_ref)
                                .cmp(b.iter().map(SmallJavaString::as_java_str))
                        }))
                    }
                    (BorrowedList::List(a), OwnedList::List(b)) => {
                        let len_ord = a.len().cmp(&b.len());
                        if len_ord.is_ne() {
                            return Some(len_ord);
                        }

                        a.iter().partial_cmp(b.iter())
                    }
                    (BorrowedList::Compound(a), OwnedList::Compound(b)) => {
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
                                if !key_ord.is_eq() {
                                    return Some(key_ord);
                                }

                                let value_ord = a.1.partial_cmp(&b.1);
                                if let Some(value_ord) = value_ord
                                    && !value_ord.is_eq()
                                {
                                    return Some(value_ord);
                                }
                            }
                        }

                        Some(Ordering::Equal)
                    }
                    (BorrowedList::IntArray(a), OwnedList::IntArray(b)) => {
                        Some(a.len().cmp(&b.len()).then_with(|| {
                            a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))
                        }))
                    }
                    (BorrowedList::LongArray(a), OwnedList::LongArray(b)) => {
                        Some(a.len().cmp(&b.len()).then_with(|| {
                            a.iter().map(Cow::as_ref).cmp(b.iter().map(Vec::as_slice))
                        }))
                    }
                    _ => unreachable!(),
                }
            }
            (Self::Compound(a), Rhs::Compound(b)) => {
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

                Some(Ordering::Equal)
            }
            (Self::IntArray(a), Rhs::IntArray(b)) => a.partial_cmp(&b.as_slice()),
            (Self::LongArray(a), Rhs::LongArray(b)) => a.partial_cmp(&b.as_slice()),
            _ => Some(self.tag().cmp(&other.tag())),
        }
    }
}

impl PartialOrd<BorrowedTag<'_>> for OwnedTag {
    fn partial_cmp(&self, other: &BorrowedTag<'_>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl PartialOrd<OwnedTag> for CowTag<'_> {
    fn partial_cmp(&self, other: &OwnedTag) -> Option<Ordering> {
        match self {
            Self::Owned(v) => v.partial_cmp(other),
            Self::Borrowed(v) => v.partial_cmp(other),
        }
    }
}

impl PartialOrd<CowTag<'_>> for OwnedTag {
    fn partial_cmp(&self, other: &CowTag<'_>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl<'a> PartialOrd<BorrowedTag<'a>> for CowTag<'a> {
    fn partial_cmp(&self, other: &BorrowedTag<'a>) -> Option<Ordering> {
        match self {
            Self::Owned(v) => v.partial_cmp(other),
            Self::Borrowed(v) => v.partial_cmp(other),
        }
    }
}

impl<'a> PartialOrd<CowTag<'a>> for BorrowedTag<'a> {
    fn partial_cmp(&self, other: &CowTag<'a>) -> Option<Ordering> {
        PartialOrd::partial_cmp(other, self).map(Ordering::reverse)
    }
}

impl FromIterator<(SmallJavaString, OwnedTag)> for OwnedTag {
    fn from_iter<I: IntoIterator<Item = (SmallJavaString, OwnedTag)>>(iter: I) -> Self {
        Self::Compound(iter.into_iter().collect())
    }
}

impl SnbtDisplayable for &OwnedTag {
    type Data = Self;

    /// Wraps the tag into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = OwnedTag::ByteArray(vec![1, 2, 3]);
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[B;1,2,3]");
    /// assert_eq!(format!("{display:#}"), "[B; 1, 2, 3]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl SnbtDisplayable for BorrowedTag<'_> {
    type Data = Self;

    /// Wraps the tag into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = BorrowedTag::ByteArray(&[1, 2, 3]);
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[B;1,2,3]");
    /// assert_eq!(format!("{display:#}"), "[B; 1, 2, 3]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl<'a> SnbtDisplayable for &'a CowTag<'a> {
    type Data = &'a CowTag<'a>;

    /// Wraps the tag into a [`SnbtDisplayer`] with the given options.
    ///
    /// # Examples
    ///
    /// ```
    /// use ::nbt2::prelude::*;
    ///
    /// let v = CowTag::from(BorrowedTag::ByteArray(&[1, 2, 3]));
    /// let display = v.display(SnbtEncodeOptions::JAVA_1_21_5);
    /// assert_eq!(format!("{display}"), "[B;1,2,3]");
    /// assert_eq!(format!("{display:#}"), "[B; 1, 2, 3]");
    /// ```
    #[inline]
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Data> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

#[cfg(feature = "arbitrary")]
mod arbitrary_impl {
    use std::cell::Cell;

    use arbitrary::Arbitrary;
    use arbitrary::Unstructured;
    use nbt2_java_string::SmallJavaString;

    use crate::OwnedTag;

    thread_local! {
        static RECURSIVE_COUNT: Cell<u32> = const {
            Cell::new(0)
        };
    }

    impl<'arbitrary> arbitrary::Arbitrary<'arbitrary> for OwnedTag {
        fn arbitrary(u: &mut arbitrary::Unstructured<'arbitrary>) -> arbitrary::Result<Self> {
            fn get_f32(u: &mut Unstructured) -> arbitrary::Result<f32> {
                loop {
                    let v: f32 = Arbitrary::arbitrary(u)?;
                    if v.is_finite() {
                        return Ok(v);
                    }
                }
            }

            fn get_f64(u: &mut Unstructured) -> arbitrary::Result<f64> {
                loop {
                    let v: f64 = Arbitrary::arbitrary(u)?;
                    if v.is_finite() {
                        return Ok(v);
                    }
                }
            }

            fn get_java_string(u: &mut Unstructured) -> arbitrary::Result<SmallJavaString> {
                loop {
                    let v: Vec<u8> = Arbitrary::arbitrary(u)?;
                    if let Ok(s) = SmallJavaString::from_modified_utf8(v.into()) {
                        return Ok(s);
                    }
                }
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

            arbitrary::details::with_recursive_count(u, &RECURSIVE_COUNT, |u| {
                Ok(
                    match (u64::from(<u32 as arbitrary::Arbitrary>::arbitrary(u)?) * 12u64) >> 32 {
                        0u64 => OwnedTag::Byte(Arbitrary::arbitrary(u)?),
                        1u64 => OwnedTag::Short(Arbitrary::arbitrary(u)?),
                        2u64 => OwnedTag::Int(Arbitrary::arbitrary(u)?),
                        3u64 => OwnedTag::Long(Arbitrary::arbitrary(u)?),
                        4u64 => OwnedTag::Float(get_f32(u)?),
                        5u64 => OwnedTag::Double(get_f64(u)?),
                        6u64 => OwnedTag::ByteArray(Arbitrary::arbitrary(u)?),
                        7u64 => OwnedTag::String(get_java_string(u)?),
                        8u64 => OwnedTag::List(Arbitrary::arbitrary(u)?),
                        9u64 => OwnedTag::Compound(get_compound(u)?),
                        10u64 => OwnedTag::IntArray(Arbitrary::arbitrary(u)?),
                        11u64 => OwnedTag::LongArray(Arbitrary::arbitrary(u)?),
                        _ => unreachable!(),
                    },
                )
            })
        }
    }
}

// TODO: replace with better function
pub(crate) fn mutf8_len(s: &SmallJavaStr) -> usize {
    let mut bytes = s.as_bytes();
    let mut len = s.len();

    while !bytes.is_empty() {
        let first = bytes[0];
        if first <= 0x7f {
            if first == 0x00 {
                len += 1;
            }

            bytes = &bytes[1..];
        } else if first <= 0xdf {
            bytes = &bytes[2..];
        } else if first <= 0xef {
            bytes = &bytes[3..];
        } else {
            len += 2;
            bytes = &bytes[4..];
        }
    }

    len
}

// TODO: figure out how to efficiently write length before data because mutf8_len is slow
pub(crate) fn write_mutf8(
    w: &mut impl std::io::Write,
    options: NbtEncodeOptions,
    v: &JavaStr,
) -> Result<(), std::io::Error> {
    let encoded = v.to_modified_utf8();

    let len = u16::try_from(encoded.len())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?;

    w.write_all(&match options.little_endian {
        true => len.to_le_bytes(),
        false => len.to_be_bytes(),
    })?;

    w.write_all(&encoded)
}
