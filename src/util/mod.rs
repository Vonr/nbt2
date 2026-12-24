//! Utilities for manipulating NBT tags.

use std::borrow::Cow;

use bytemuck::{AnyBitPattern, NoUninit};

pub mod compound;

#[inline]
#[allow(unused_variables)]
#[allow(clippy::similar_names)]
pub(crate) fn reinterpet_bytes<const N: usize, T: AnyBitPattern>(
    elems: &[u8],
    from_le_bytes: fn([u8; N]) -> T,
    from_be_bytes: fn([u8; N]) -> T,
    little_endian: bool,
) -> Cow<'_, [T]> {
    cfg_select! {
        target_endian = "big" => match little_endian {
            true => elems.as_chunks().0.iter().map(|&a| from_le(a)).collect(),
            false => bytemuck::cast_slice(elems).into(),
        },
        target_endian = "little" => match little_endian {
            true => bytemuck::cast_slice(elems).into(),
            false => elems.as_chunks().0.iter().map(|&a| from_be_bytes(a)).collect(),
        },
    }
}

#[inline]
#[allow(unused_variables)]
#[allow(clippy::similar_names)]
pub(crate) fn write_slice_endianed<const N: usize, T: NoUninit>(
    w: &mut impl std::io::Write,
    elems: &[T],
    to_le_bytes: fn(T) -> [u8; N],
    to_be_bytes: fn(T) -> [u8; N],
    little_endian: bool,
) -> std::io::Result<()> {
    cfg_select! {
        target_endian = "big" => match little_endian {
            true => {
                for e in elems {
                    w.write_all(&to_le_bytes(*e))?;
                }
                Ok(())
            }
            false => w.write_all(bytemuck::cast_slice(elems)),
        },
        target_endian = "little" => match little_endian {
            true => w.write_all(bytemuck::cast_slice(elems)),
            false => {
                for e in elems {
                    w.write_all(&to_be_bytes(*e))?;
                }
                Ok(())
            }
        },
    }
}
