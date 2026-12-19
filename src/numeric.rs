//! Enums for numeric tags, used during parsing

use std::num::TryFromIntError;

use crate::{BorrowedTag, OwnedTag};

/// Enum representing an integral number that is valid in NBT.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Integral {
    Byte(i8),
    Short(i16),
    Int(i32),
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

/// Enum representing an floating point number that is valid in NBT.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Float {
    Single(f32),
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
