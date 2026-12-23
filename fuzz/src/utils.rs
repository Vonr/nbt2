#![allow(dead_code)]

use nbt2::{OwnedList, OwnedTag};

pub fn dedup_tag(tag: &mut OwnedTag) {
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

pub fn dedup_tag_in_list(list: &mut OwnedList) {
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
