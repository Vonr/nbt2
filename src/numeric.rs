//! Enums for numeric tags, used during parsing

use std::{fmt::Display, num::TryFromIntError};

use crate::{BorrowedTag, OwnedTag, TagType};

/// Enum representing an integral number that is valid in NBT.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum Integral {
    /// 8-bit signed integer.
    Byte(i8),
    /// 16-bit signed integer.
    Short(i16),
    /// 32-bit signed integer.
    Int(i32),
    /// 64-bit signed integer.
    Long(i64),
}

impl From<Integral> for OwnedTag {
    fn from(value: Integral) -> Self {
        match value {
            Integral::Byte(v) => Self::Byte(v),
            Integral::Short(v) => Self::Short(v),
            Integral::Int(v) => Self::Int(v),
            Integral::Long(v) => Self::Long(v),
        }
    }
}

impl From<Integral> for BorrowedTag<'_> {
    fn from(value: Integral) -> Self {
        match value {
            Integral::Byte(v) => Self::Byte(v),
            Integral::Short(v) => Self::Short(v),
            Integral::Int(v) => Self::Int(v),
            Integral::Long(v) => Self::Long(v),
        }
    }
}

impl From<Integral> for i64 {
    fn from(value: Integral) -> Self {
        match value {
            Integral::Byte(v) => v.into(),
            Integral::Short(v) => v.into(),
            Integral::Int(v) => v.into(),
            Integral::Long(v) => v,
        }
    }
}

impl TryFrom<Integral> for i32 {
    type Error = TryFromIntError;

    fn try_from(value: Integral) -> Result<Self, Self::Error> {
        match value {
            Integral::Byte(v) => Ok(v.into()),
            Integral::Short(v) => Ok(v.into()),
            Integral::Int(v) => Ok(v),
            Integral::Long(v) => Self::try_from(v),
        }
    }
}

impl TryFrom<Integral> for i16 {
    type Error = TryFromIntError;

    fn try_from(value: Integral) -> Result<Self, Self::Error> {
        match value {
            Integral::Byte(v) => Ok(v.into()),
            Integral::Short(v) => Ok(v),
            Integral::Int(v) => Self::try_from(v),
            Integral::Long(v) => Self::try_from(v),
        }
    }
}

impl TryFrom<Integral> for i8 {
    type Error = TryFromIntError;

    fn try_from(value: Integral) -> Result<Self, Self::Error> {
        match value {
            Integral::Byte(v) => Ok(v),
            Integral::Short(v) => Self::try_from(v),
            Integral::Int(v) => Self::try_from(v),
            Integral::Long(v) => Self::try_from(v),
        }
    }
}

macro_rules! try_from_integral {
    ($($ty:ty),*$(,)?) => {
        $(
            impl TryFrom<Integral> for $ty {
                type Error = TryFromIntError;

                fn try_from(value: Integral) -> Result<Self, Self::Error> {
                    match value {
                        Integral::Byte(v) => Self::try_from(v),
                        Integral::Short(v) => Self::try_from(v),
                        Integral::Int(v) => Self::try_from(v),
                        Integral::Long(v) => Self::try_from(v),
                    }
                }
            }
        )*
    };
}

try_from_integral!(u8, u16, u32, u64);

/// The error type for attempting to convert a non-integral tag to a [`Integral`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedIntegralError(TagType);

impl Display for ExpectedIntegralError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "expected float or double but got {:?}", self.0)
    }
}

impl std::error::Error for ExpectedIntegralError {}

impl TryFrom<OwnedTag> for Integral {
    type Error = ExpectedIntegralError;

    fn try_from(value: OwnedTag) -> Result<Self, Self::Error> {
        match value {
            OwnedTag::Byte(v) => Ok(Self::Byte(v)),
            OwnedTag::Short(v) => Ok(Self::Short(v)),
            OwnedTag::Int(v) => Ok(Self::Int(v)),
            OwnedTag::Long(v) => Ok(Self::Long(v)),
            _ => Err(ExpectedIntegralError(value.tag())),
        }
    }
}

impl Display for Integral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Integral::Byte(v) => {
                v.fmt(f)?;
                f.write_str("B")
            }
            Integral::Short(v) => {
                v.fmt(f)?;
                f.write_str("S")
            }
            Integral::Int(v) => v.fmt(f),
            Integral::Long(v) => {
                v.fmt(f)?;
                f.write_str("L")
            }
        }
    }
}

/// Enum representing an floating point number that is valid in NBT.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum Float {
    /// 32-bit floating point number.
    Single(f32),
    /// 64-bit floating point number.
    Double(f64),
}

impl From<Float> for OwnedTag {
    fn from(value: Float) -> Self {
        match value {
            Float::Single(v) => Self::Float(v),
            Float::Double(v) => Self::Double(v),
        }
    }
}

impl From<Float> for BorrowedTag<'_> {
    fn from(value: Float) -> Self {
        match value {
            Float::Single(v) => Self::Float(v),
            Float::Double(v) => Self::Double(v),
        }
    }
}

impl From<Float> for f64 {
    fn from(value: Float) -> Self {
        match value {
            Float::Single(v) => v.into(),
            Float::Double(v) => v,
        }
    }
}

/// The error type for attempting to convert a non-float tag to a [`Float`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedFloatError(TagType);

impl Display for ExpectedFloatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "expected float or double but got {:?}", self.0)
    }
}

impl std::error::Error for ExpectedFloatError {}

impl TryFrom<OwnedTag> for Float {
    type Error = ExpectedFloatError;

    fn try_from(value: OwnedTag) -> Result<Self, Self::Error> {
        match value {
            OwnedTag::Float(v) => Ok(Self::Single(v)),
            OwnedTag::Double(v) => Ok(Self::Double(v)),
            _ => Err(ExpectedFloatError(value.tag())),
        }
    }
}

impl Display for Float {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Float::Single(v) => {
                v.fmt(f)?;
                f.write_str("F")
            }
            Float::Double(v) => {
                v.fmt(f)?;
                f.write_str("D")
            }
        }
    }
}
