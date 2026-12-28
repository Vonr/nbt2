//! NBT encoding and decoding.

pub mod parsers;

/// Options to control NBT decoding.
#[non_exhaustive]
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[allow(clippy::struct_excessive_bools)]
pub struct NbtDecodeOptions {
    /// Allows preallocation up to this amount of bytes
    pub preallocation_max: usize,

    /// Uses little endian for numbers, e.g. for Bedrock Edition.
    pub little_endian: bool,

    /// Allows int arrays.
    pub int_arrays: bool,

    /// Allows long arrays.
    pub long_arrays: bool,

    /// Allows singleton compound wrappers with empty string keys inside heterogeneous lists.
    pub heterogeneous_lists: bool,

    /// Enables deduplicating entries in compounds, disable to handle it yourself.
    pub deduplicate_compounds: bool,
}

impl NbtDecodeOptions {
    /// Options mirroring Java 1.0.0's behaviour.
    pub const JAVA_1_0_0: Self = Self {
        preallocation_max: 0,
        little_endian: false,
        int_arrays: false,
        long_arrays: false,
        heterogeneous_lists: false,
        deduplicate_compounds: true,
    };

    /// Options mirroring Java 1.2.1's behaviour.
    pub const JAVA_1_2_1: Self = Self {
        int_arrays: true,
        ..Self::JAVA_1_0_0
    };

    /// Options mirroring Java 1.12.0's behaviour.
    pub const JAVA_1_12_0: Self = Self {
        long_arrays: true,
        ..Self::JAVA_1_2_1
    };

    /// Options mirroring Java 1.21.5's behaviour.
    pub const JAVA_1_21_5: Self = Self {
        heterogeneous_lists: true,
        ..Self::JAVA_1_12_0
    };

    /// Sets [`Self::preallocation_max`] to the given value.
    #[must_use]
    pub fn with_preallocation_max(self, preallocation_max: usize) -> Self {
        Self {
            preallocation_max,
            ..self
        }
    }

    /// Set [`Self::little_endian`] to `true`.
    #[must_use]
    pub fn with_le(self) -> Self {
        Self {
            little_endian: true,
            ..self
        }
    }

    /// Set [`Self::little_endian`] to `false`.
    #[must_use]
    pub fn with_be(self) -> Self {
        Self {
            little_endian: false,
            ..self
        }
    }

    /// Set [`Self::deduplicate_compounds`] to the given value.
    #[must_use]
    pub fn with_deduplicate_compounds(self, deduplicate_compounds: bool) -> Self {
        Self {
            deduplicate_compounds,
            ..self
        }
    }
}

/// Options to control NBT encoding.
#[non_exhaustive]
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[allow(clippy::struct_excessive_bools)]
pub struct NbtEncodeOptions {
    /// Uses little endian for numbers, used by Bedrock Edition.
    pub little_endian: bool,

    /// Allows int arrays.
    pub int_arrays: bool,

    /// Allows long arrays.
    pub long_arrays: bool,

    /// Allows singleton compound wrappers with empty string keys inside heterogeneous lists.
    pub heterogeneous_lists: bool,

    /// Enables deduplicating entries in compounds, disable to handle it yourself.
    pub deduplicate_compounds: bool,
}

impl NbtEncodeOptions {
    /// Options mirroring Java 1.0.0's behaviour.
    pub const JAVA_1_0_0: Self = Self {
        little_endian: false,
        int_arrays: false,
        long_arrays: false,
        heterogeneous_lists: false,
        deduplicate_compounds: true,
    };

    /// Options mirroring Java 1.2.1's behaviour.
    pub const JAVA_1_2_1: Self = Self {
        int_arrays: true,
        ..Self::JAVA_1_0_0
    };

    /// Options mirroring Java 1.12.0's behaviour.
    pub const JAVA_1_12_0: Self = Self {
        long_arrays: true,
        ..Self::JAVA_1_2_1
    };

    /// Options mirroring Java 1.21.5's behaviour.
    pub const JAVA_1_21_5: Self = Self {
        heterogeneous_lists: true,
        ..Self::JAVA_1_12_0
    };

    /// Set [`Self::little_endian`] to `true`.
    #[must_use]
    pub fn with_le(self) -> Self {
        Self {
            little_endian: true,
            ..self
        }
    }

    /// Set [`Self::little_endian`] to `false`.
    #[must_use]
    pub fn with_be(self) -> Self {
        Self {
            little_endian: false,
            ..self
        }
    }

    /// Set [`Self::deduplicate_compounds`] to the given value.
    #[must_use]
    pub fn with_deduplicate_compounds(self, deduplicate_compounds: bool) -> Self {
        Self {
            deduplicate_compounds,
            ..self
        }
    }
}
