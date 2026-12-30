#![forbid(unsafe_code)]
#![allow(clippy::type_complexity)]
#![warn(clippy::pedantic)]
#![allow(clippy::match_bool)]
#![allow(clippy::single_match)]
#![allow(clippy::single_match_else)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::items_after_statements)]
#![warn(missing_docs)]

//! # nbt2
//!
//! NBT and SNBT library prioritizing vanilla-parity and multi-version compatibility.
//!
//! Start by looking at [`nbt_parser`] and [`snbt_parser`].
//!
//! ### Versioning
//!
//! Fixes to vanilla-parity will be considered patches even if they cause parsers to stop
//! accepting some input.
//! - This includes changing the values of the built-in NBT/SNBT encode/decode options if
//!   deviations from vanilla are found.
//!
//! Any API change will lead to a bump in the major version, these will happen as frequently
//! as needed in order to maintain vanilla-parity and multi-version compatibility.
//!
//! ### On serde
//!
//! serde is not currently supported and not considered a priority, but merge requests to
//! introduce it under a feature flag may be accepted depending on quality.

pub use nbt2_java_string as java_string;
pub use winnow;

pub mod list;
pub mod macros;
pub mod nbt;
pub mod numeric;
pub mod snbt;
pub mod tag;
pub mod util;

pub use list::{BorrowedList, CowList, OwnedList};
pub use nbt::parsers::nbt_parser;
pub use nbt::{NbtDecodeOptions, NbtEncodeOptions};
pub use snbt::parsers::snbt_parser;
pub use snbt::{SnbtDecodeOptions, SnbtEncodeOptions};
pub use tag::{BorrowedTag, CowTag, OwnedTag, TagType};

/// Prelude containing common types, functions, and traits
pub mod prelude {
    pub use winnow::Parser as _;

    pub use crate::list::{BorrowedList, CowList, OwnedList};
    pub use crate::macros::owned_tag;
    pub use crate::nbt::parsers::nbt_parser;
    pub use crate::nbt::{NbtDecodeOptions, NbtEncodeOptions};
    pub use crate::snbt::display::SnbtDisplayable as _;
    pub use crate::snbt::parsers::snbt_parser;
    pub use crate::snbt::{SnbtDecodeOptions, SnbtEncodeOptions};
    pub use crate::tag::{BorrowedTag, CowTag, OwnedTag, TagType};
}
