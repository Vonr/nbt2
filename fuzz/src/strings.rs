use honggfuzz::{
    arbitrary::{Arbitrary, Unstructured},
    fuzz,
};
use nbt2::{java_string::SmallJavaString, prelude::*};

fn main() {
    loop {
        fuzz(|data| {
            let mut u = Unstructured::new(data);

            let Ok(s) = Vec::<u8>::arbitrary(&mut u) else {
                return;
            };

            if s.is_empty() {
                return;
            }

            let Ok(mut s) = SmallJavaString::from_modified_utf8(s.into()) else {
                return;
            };

            s.insert(0, '"');
            s.push('"');

            let tag = BorrowedTag::String(&s);
            let snbt = tag.display(SnbtEncodeOptions::JAVA_1_21_5).to_string();

            if let Ok(parsed) =
                nbt2::snbt::parsers::strings::quoted_string_parser(SnbtDecodeOptions::JAVA_1_21_5)
                    .parse(&snbt)
            {
                assert_eq!(s, parsed);
            }

            let mut nbt = Vec::new();
            tag.write_untagged(&mut nbt, NbtEncodeOptions::JAVA_1_21_5)
                .unwrap();

            let parsed = nbt2::nbt::parsers::string_parser(NbtDecodeOptions::JAVA_1_21_5)
                .parse(&nbt)
                .unwrap();
            assert_eq!(s, parsed);
        });
    }
}
