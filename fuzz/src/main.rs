use honggfuzz::fuzz;
use nbt2::prelude::*;

fn main() {
    loop {
        fuzz!(|tag: OwnedTag| {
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
            assert_eq!(tag, parsed);
        });
    }
}

#[allow(unused)]
mod utils {
    use super::*;

    fn dedup_tag(tag: &mut OwnedTag) {
        match tag {
            OwnedTag::List(list) => dedup_tag_in_list(list),
            OwnedTag::Compound(compound) => {
                nbt2::util::compound::deduplicate_compound(compound);
                for (_, v) in compound {
                    dedup_tag(v);
                }
            }
            _ => {}
        }
    }

    fn dedup_tag_in_list(list: &mut OwnedList) {
        match list {
            OwnedList::List(lists) => {
                for inner in lists {
                    dedup_tag_in_list(inner);
                }
            }
            OwnedList::Compound(compounds) => {
                for compound in compounds {
                    nbt2::util::compound::deduplicate_compound(compound);
                    for (_, v) in compound {
                        dedup_tag(v);
                    }
                }
            }
            _ => {}
        }
    }
}
