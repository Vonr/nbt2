use honggfuzz::{
    arbitrary::{Arbitrary, Unstructured},
    fuzz,
};
use nbt2::prelude::*;

fn main() {
    loop {
        fuzz(|data| {
            let mut u = Unstructured::new(data);

            let Ok(tag) = OwnedTag::arbitrary(&mut u) else {
                return;
            };

            // let mut tag = tag;
            // dedup_tag(&mut tag);
            let expected_len = tag.serialized_size() as usize;
            let mut buf = Vec::with_capacity(expected_len);
            tag.write(
                &mut buf,
                NbtEncodeOptions::JAVA_1_21_5.with_deduplicate_compounds(false),
            )
            .unwrap();
            if buf.len() != expected_len {
                panic!(
                    "expected serialized size to be {expected_len} but got {} on input {:?}\noutput: {:?}",
                    buf.len(),
                    tag,
                    buf,
                );
            }

            let parsed =
                nbt_parser(NbtDecodeOptions::JAVA_1_21_5.with_deduplicate_compounds(false))
                    .parse(&buf)
                    .unwrap();
            if parsed != tag {
                panic!("{buf:?} was parsed into {parsed:?} but {tag:?} was expected");
            }

            let snbt = tag.display(SnbtEncodeOptions::JAVA_1_21_5).to_string();
            let _parsed =
                snbt_parser(SnbtDecodeOptions::JAVA_1_21_5.with_deduplicate_compounds(false))
                    .parse(&snbt)
                    .unwrap();
        });
    }
}
