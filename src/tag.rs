//! NBT tags and types.

use std::{borrow::Cow, cmp::Ordering, fmt::Display};

use compact_str::CompactString;

use crate::{
    list::{BorrowedList, OwnedList},
    nbt::{NbtDecodeOptions, NbtEncodeOptions},
    snbt::{
        SnbtEncodeOptions,
        display::{SnbtDisplayable, SnbtDisplayer},
    },
};

/// Represents the type of an NBT tag
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum TagType {
    End = 0,
    Byte = 1,
    Short = 2,
    Int = 3,
    Long = 4,
    Float = 5,
    Double = 6,
    ByteArray = 7,
    String = 8,
    List = 9,
    Compound = 10,
    IntArray = 11,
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
    fn parse_next(&mut self, input: &mut I) -> winnow::Result<TagType, E> {
        (*self as u8).value(*self).parse_next(input)
    }
}

/// Owned NBT tag
#[derive(Clone, PartialEq, Debug)]
pub enum OwnedTag {
    End,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(OwnedList),
    Compound(Vec<(CompactString, OwnedTag)>),
    IntArray(Vec<i32>),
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

    pub fn wrap(self) -> Vec<(CompactString, OwnedTag)> {
        match self {
            Self::Compound(compound) => compound,
            _ => vec![(CompactString::default(), self)],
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
                BorrowedTag::Int(
                    i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                )
                .write_untagged(w, options)?;

                w.write_all(bytemuck::cast_slice(v))
            }
            Self::String(v) => {
                // TODO: use a future `encode_into(&mut io::Write)`
                let encoded = simd_cesu8::mutf8::encode(v);

                w.write_all(&match options.little_endian {
                    true => u16::try_from(encoded.len())
                        .map_err(|_| Error::from(ErrorKind::InvalidData))?
                        .to_le_bytes(),
                    false => u16::try_from(encoded.len())
                        .map_err(|_| Error::from(ErrorKind::InvalidData))?
                        .to_be_bytes(),
                })?;

                w.write_all(&encoded)
            }
            Self::List(v) => v.write(w, options),
            Self::Compound(v) => {
                for (k, v) in v.iter() {
                    w.write_all(&[v.tag() as u8])?;
                    BorrowedTag::String(k).write_untagged(w, options)?;
                    v.write_untagged(w, options)?;
                }

                w.write_all(&[TagType::End as u8])
            }
            Self::IntArray(v) => {
                if options.int_arrays {
                    BorrowedTag::Int(
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                    )
                    .write_untagged(w, options)?;

                    cfg_select! {
                        target_endian = "big" => match options.little_endian {
                            true => {
                                for e in v {
                                    w.write_all(&e.to_le_bytes())?;
                                }
                                Ok(())
                            }
                            false => w.write_all(bytemuck::cast_slice(v)),
                        },
                        target_endian = "little" => match options.little_endian {
                            true => w.write_all(bytemuck::cast_slice(v)),
                            false => {
                                for e in v {
                                    w.write_all(&e.to_be_bytes())?;
                                }
                                Ok(())
                            }
                        },
                    }
                } else {
                    BorrowedList::Int(v).write(w, options)
                }
            }
            Self::LongArray(v) => {
                if options.long_arrays {
                    BorrowedTag::Int(
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                    )
                    .write_untagged(w, options)?;

                    cfg_select! {
                        target_endian = "big" => match options.little_endian {
                            true => {
                                for e in v {
                                    w.write_all(&e.to_le_bytes())?;
                                }
                                Ok(())
                            }
                            false => w.write_all(bytemuck::cast_slice(v)),
                        },
                        target_endian = "little" => match options.little_endian {
                            true => w.write_all(bytemuck::cast_slice(v)),
                            false => {
                                for e in v {
                                    w.write_all(&e.to_be_bytes())?;
                                }
                                Ok(())
                            }
                        },
                    }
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

// Borrowed NBT tag
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BorrowedTag<'a> {
    End,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(&'a [i8]),
    String(&'a str),
    List(BorrowedList<'a>),
    Compound(&'a [(Cow<'a, str>, CowTag<'a>)]),
    IntArray(&'a [i32]),
    LongArray(&'a [i64]),
}

impl<'a> BorrowedTag<'a> {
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
    ///     BorrowedTag::ByteArray(&[1, 2, 3]).into_owned(),
    ///     OwnedTag::ByteArray(vec![1, 2, 3]),
    /// );
    /// ```
    pub fn into_owned(&self) -> OwnedTag {
        match self {
            Self::End => OwnedTag::End,
            Self::Byte(v) => OwnedTag::Byte(*v),
            Self::Short(v) => OwnedTag::Short(*v),
            Self::Int(v) => OwnedTag::Int(*v),
            Self::Long(v) => OwnedTag::Long(*v),
            Self::Float(v) => OwnedTag::Float(*v),
            Self::Double(v) => OwnedTag::Double(*v),
            Self::ByteArray(v) => OwnedTag::ByteArray(v.to_vec()),
            Self::String(v) => OwnedTag::String(v.to_string()),
            Self::List(v) => OwnedTag::List(v.into_owned()),
            Self::Compound(v) => v
                .iter()
                .map(|(k, v)| (CompactString::new(k), v.clone().into_owned()))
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
                BorrowedTag::Int(
                    i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                )
                .write_untagged(w, options)?;

                w.write_all(bytemuck::cast_slice(v))
            }
            Self::String(v) => {
                // TODO: use a future `encode_into(&mut io::Write)`
                let encoded = simd_cesu8::mutf8::encode(v);

                w.write_all(&match options.little_endian {
                    true => u16::try_from(encoded.len())
                        .map_err(|_| Error::from(ErrorKind::InvalidData))?
                        .to_le_bytes(),
                    false => u16::try_from(encoded.len())
                        .map_err(|_| Error::from(ErrorKind::InvalidData))?
                        .to_be_bytes(),
                })?;

                w.write_all(&encoded)
            }
            Self::List(v) => v.write(w, options),
            Self::Compound(v) => {
                for e in v.iter() {
                    w.write_all(&[e.1.tag() as u8])?;
                    BorrowedTag::String(&e.0).write_untagged(w, options)?;
                    e.1.write_untagged(w, options)?;
                }

                w.write_all(&[TagType::End as u8])
            }
            Self::IntArray(v) => {
                if options.int_arrays {
                    BorrowedTag::Int(
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                    )
                    .write_untagged(w, options)?;

                    cfg_select! {
                        target_endian = "big" => match options.little_endian {
                            true => {
                                for e in v {
                                    w.write_all(&e.to_le_bytes())?;
                                }
                                Ok(())
                            }
                            false => w.write_all(bytemuck::cast_slice(v)),
                        },
                        target_endian = "little" => match options.little_endian {
                            true => w.write_all(bytemuck::cast_slice(v)),
                            false => {
                                for e in *v {
                                    w.write_all(&e.to_be_bytes())?;
                                }
                                Ok(())
                            }
                        },
                    }
                } else {
                    BorrowedList::Int(v).write(w, options)
                }
            }
            Self::LongArray(v) => {
                if options.long_arrays {
                    BorrowedTag::Int(
                        i32::try_from(v.len()).map_err(|_| Error::from(ErrorKind::InvalidData))?,
                    )
                    .write_untagged(w, options)?;

                    cfg_select! {
                        target_endian = "big" => match options.little_endian {
                            true => {
                                for e in v {
                                    w.write_all(&e.to_le_bytes())?;
                                }
                                Ok(())
                            }
                            false => w.write_all(bytemuck::cast_slice(v)),
                        },
                        target_endian = "little" => match options.little_endian {
                            true => w.write_all(bytemuck::cast_slice(v)),
                            false => {
                                for e in *v {
                                    w.write_all(&e.to_be_bytes())?;
                                }
                                Ok(())
                            }
                        },
                    }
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
    Owned(OwnedTag),
    Borrowed(BorrowedTag<'a>),
}

impl<'a> CowTag<'a> {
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
    pub fn into_owned(self) -> OwnedTag {
        match self {
            CowTag::Owned(v) => v,
            CowTag::Borrowed(v) => v.into_owned(),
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
    String => String,
    OwnedList => List,
    Vec<i32> => IntArray,
    Vec<i64> => LongArray,
}

impl From<Vec<(CompactString, OwnedTag)>> for OwnedTag {
    fn from(value: Vec<(CompactString, OwnedTag)>) -> Self {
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
    &'a str => String,
    &'a [(Cow<'a, str>, CowTag<'a>)] => Compound,
    BorrowedList<'a> => List,
    &'a [i32] => IntArray,
    &'a [i64] => LongArray,
}

impl<'a> From<()> for BorrowedTag<'a> {
    fn from((): ()) -> Self {
        Self::End
    }
}

impl<'a> From<()> for CowTag<'a> {
    fn from((): ()) -> Self {
        Self::Owned(OwnedTag::End)
    }
}

impl PartialEq<OwnedTag> for BorrowedTag<'_> {
    fn eq(&self, other: &OwnedTag) -> bool {
        use OwnedTag as Rhs;

        match (self, other) {
            (Self::End, Rhs::End) => true,
            (Self::Byte(a), Rhs::Byte(b)) => a == b,
            (Self::Short(a), Rhs::Short(b)) => a == b,
            (Self::Int(a), Rhs::Int(b)) => a == b,
            (Self::Long(a), Rhs::Long(b)) => a == b,
            (Self::Float(a), Rhs::Float(b)) => a == b,
            (Self::Double(a), Rhs::Double(b)) => a == b,
            (Self::ByteArray(a), Rhs::ByteArray(b)) => a == b,
            (Self::String(a), Rhs::String(b)) => a == b,
            (Self::List(a), Rhs::List(b)) => a == b,
            (Self::Compound(a), Rhs::Compound(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b.iter())
                        .all(|((ak, av), (bk, bv))| **ak == **bk && av == bv)
            }
            (Self::IntArray(a), Rhs::IntArray(b)) => a == b,
            (Self::LongArray(a), Rhs::LongArray(b)) => a == b,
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

impl<'a> PartialOrd<OwnedTag> for BorrowedTag<'a> {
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
            (Self::String(a), Rhs::String(b)) => a.partial_cmp(&b.as_str()),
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
                            a.iter().map(Cow::as_ref).cmp(b.iter().map(String::as_str))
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
                                let key_ord = Ord::cmp(&*a.0, b.0.as_str());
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
                    let key_ord = Ord::cmp(&*a.0, b.0.as_str());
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

impl FromIterator<(CompactString, OwnedTag)> for OwnedTag {
    fn from_iter<I: IntoIterator<Item = (CompactString, OwnedTag)>>(iter: I) -> Self {
        Self::Compound(iter.into_iter().collect())
    }
}

impl SnbtDisplayable for &OwnedTag {
    type Output = Self;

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
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Output> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl SnbtDisplayable for BorrowedTag<'_> {
    type Output = Self;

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
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Output> {
        SnbtDisplayer {
            data: self,
            options,
        }
    }
}

impl<'a> SnbtDisplayable for &'a CowTag<'a> {
    type Output = &'a CowTag<'a>;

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
    fn display(self, options: SnbtEncodeOptions) -> SnbtDisplayer<Self::Output> {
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
    use compact_str::CompactString;

    use crate::OwnedList;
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

            fn get_compound(
                u: &mut Unstructured,
            ) -> arbitrary::Result<Vec<(CompactString, OwnedTag)>> {
                loop {
                    let v: Vec<(CompactString, OwnedTag)> = Arbitrary::arbitrary(u)?;
                    if v.iter().all(|(k, _)| !k.is_empty()) {
                        return Ok(v);
                    }
                }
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
                        7u64 => OwnedTag::String(Arbitrary::arbitrary(u)?),
                        8u64 => OwnedTag::List(Arbitrary::arbitrary(u)?),
                        9u64 => OwnedTag::Compound(get_compound(u)?),
                        10u64 => OwnedTag::IntArray(Arbitrary::arbitrary(u)?),
                        11u64 => OwnedTag::LongArray(Arbitrary::arbitrary(u)?),
                        _ => unreachable!(),
                    },
                )
            })
        }

        fn size_hint(depth: usize) -> (usize, ::core::option::Option<usize>) {
            Self::try_size_hint(depth).unwrap_or_default()
        }

        #[inline]
        fn try_size_hint(
            depth: usize,
        ) -> Result<(usize, Option<usize>), arbitrary::MaxRecursionReached> {
            use arbitrary::Arbitrary;
            use arbitrary::size_hint::*;

            Ok(and(
                <u32 as Arbitrary>::size_hint(depth),
                try_recursion_guard(depth, |depth| {
                    Ok(or_all(&[
                        Ok(and_all(&[]))?,
                        Ok(and_all(&[<i8 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<i16 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<i32 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<i64 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<f32 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<f64 as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<Vec<i8> as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<String as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<OwnedList as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[
                            <Vec<(CompactString, OwnedTag)> as Arbitrary>::try_size_hint(depth)?,
                        ]))?,
                        Ok(and_all(&[<Vec<i32> as Arbitrary>::try_size_hint(depth)?]))?,
                        Ok(and_all(&[<Vec<i64> as Arbitrary>::try_size_hint(depth)?]))?,
                    ]))
                })?,
            ))
        }
    }
}

// TODO: replace with better function, hopefully from simd_cesu8
pub(crate) fn mutf8_len(s: &str) -> usize {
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
