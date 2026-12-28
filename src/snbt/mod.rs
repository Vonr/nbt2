//! SNBT encoding and decoding.

pub mod display;
pub mod parsers;

/// Options to control SNBT decoding.
#[non_exhaustive]
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[allow(clippy::struct_excessive_bools)]
pub struct SnbtDecodeOptions {
    /// Allows basic escape sequences in strings (`\'`, `\"`, and `\\`).
    ///
    /// Since Java 1.0.0.
    pub escape_sequences: bool,

    /// Allows int arrays.
    ///
    /// Since Java 1.2.1.
    pub int_arrays: bool,

    /// Allows long arrays.
    ///
    /// Since Java 1.12.0.
    pub long_arrays: bool,

    /// Allows strings with single quotes.
    ///
    /// Since Java 1.14.0.
    pub single_quotes: bool,

    /// Allows freeform numerals like `2.E1`, `.2e+3`, and `123_456`.
    ///
    /// Since Java 1.21.5.
    pub freeform_numerals: bool,

    /// Allows radix prefixes on integrals (`0x`, `0b`).
    ///
    /// Since Java 1.21.5.
    pub integral_radixes: bool,

    /// Allows signedness suffixes on integrals.
    ///
    /// Since Java 1.21.5.
    pub signed_integrals: bool,

    /// Allows trailing commas in arrays, lists, and compounds.
    ///
    /// Since Java 1.21.5.
    pub trailing_commas: bool,

    /// Allows heterogeneous lists which internally wraps non-compound tags into a singleton.
    /// compound with an empty key.
    ///
    /// Since Java 1.21.5.
    pub heterogeneous_lists: bool,

    /// Enables the `bool(num) -> byte` operator.
    ///
    /// Since Java 1.21.5.
    pub bool_operator: bool,

    /// Enables the `uuid(str) -> [I; 4]` operator.
    ///
    /// Since Java 1.21.5.
    pub uuid_operator: bool,

    /// Allows extended escape sequences in strings (`\xNN`, `\uNNNN`, `\UNNNNNNNN`, `\N{Name}`, `\b`, `\s`, `\t`, `\n`, `\f`, and `\r`).
    ///
    /// Requires [`Self::escape_sequences`] to be `true` in order to be effective.
    ///
    /// Since Java 1.21.5.
    pub extended_escape_sequences: bool,

    /// Allows narrower elements inside arrays e.g. `[I; 1B, 2S, 3I]`.
    ///
    /// Since Java 1.21.5.
    pub narrow_array_elements: bool,

    /// Enables deduplicating entries in compounds, disable to handle it yourself.
    ///
    /// Since Java 1.0.0.
    pub deduplicate_compounds: bool,
}

impl SnbtDecodeOptions {
    /// Options mirroring Java 1.0.0's behaviour.
    pub const JAVA_1_0_0: Self = Self {
        escape_sequences: true,
        int_arrays: false,
        long_arrays: false,
        single_quotes: false,
        freeform_numerals: false,
        integral_radixes: false,
        signed_integrals: false,
        trailing_commas: false,
        heterogeneous_lists: false,
        bool_operator: false,
        uuid_operator: false,
        extended_escape_sequences: false,
        narrow_array_elements: false,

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

    /// Options mirroring Java 1.14.0's behaviour.
    pub const JAVA_1_14_0: Self = Self {
        single_quotes: true,
        ..Self::JAVA_1_12_0
    };

    /// Options mirroring Java 1.21.5's behaviour.
    pub const JAVA_1_21_5: Self = Self {
        freeform_numerals: true,
        integral_radixes: true,
        signed_integrals: true,
        escape_sequences: true,
        trailing_commas: true,
        heterogeneous_lists: true,
        bool_operator: true,
        uuid_operator: true,
        extended_escape_sequences: true,
        narrow_array_elements: true,
        ..Self::JAVA_1_14_0
    };

    /// Set [`Self::deduplicate_compounds`] to the given value.
    #[must_use]
    pub fn with_deduplicate_compounds(self, deduplicate_compounds: bool) -> Self {
        Self {
            deduplicate_compounds,
            ..self
        }
    }
}

/// Options to control SNBT encoding.
#[non_exhaustive]
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[allow(clippy::struct_excessive_bools)]
pub struct SnbtEncodeOptions {
    /// Escapes basic sequences in strings (`\'`, `\"`, and `\\`).
    ///
    /// Since Java 1.0.0.
    pub escape_sequences: bool,

    /// Allows int arrays.
    ///
    /// Since Java 1.2.1.
    pub int_arrays: bool,

    /// Allows long arrays.
    ///
    /// Since Java 1.12.0.
    pub long_arrays: bool,

    /// Allows strings with single quotes.
    ///
    /// Since Java 1.14.0.
    pub single_quotes: bool,

    /// Represent singleton compound tags with empty keys in lists as their singleton value.
    ///
    /// Since Java 1.21.5.
    pub heterogeneous_lists: bool,

    /// Escape extended sequences in strings (`\xNN`, `\uNNNN`, `\UNNNNNNNN`, `\N{Name}`, `\b`, `\s`, `\t`, `\n`, `\f`, and `\r`).
    ///
    /// Requires [`Self::escape_sequences`] to be `true` in order to be effective.
    ///
    /// Since Java 1.21.5.
    pub extended_escape_sequences: bool,
}

impl SnbtEncodeOptions {
    /// Options mirroring Java 1.0.0's behaviour.
    pub const JAVA_1_0_0: Self = Self {
        escape_sequences: true,
        int_arrays: false,
        long_arrays: false,
        single_quotes: false,
        heterogeneous_lists: false,
        extended_escape_sequences: false,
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

    /// Options mirroring Java 1.14.0's behaviour.
    pub const JAVA_1_14_0: Self = Self {
        single_quotes: true,
        ..Self::JAVA_1_12_0
    };

    /// Options mirroring Java 1.21.5's behaviour.
    pub const JAVA_1_21_5: Self = Self {
        heterogeneous_lists: true,
        extended_escape_sequences: true,
        ..Self::JAVA_1_12_0
    };
}
