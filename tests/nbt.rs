use nbt2::{nbt::parsers::compound::root_compound_parser, prelude::*};

#[test]
fn complex() {
    let parser = || {
        root_compound_parser(NbtDecodeOptions::JAVA_1_21_5).map(|(_, v)| {
            v.into_iter()
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect::<OwnedTag>()
        })
    };

    let complex = include_bytes!("./data/complex.dat");
    let complex = parser().parse(complex).unwrap();

    let expected_len = complex.serialized_size() as usize;
    let mut v = Vec::with_capacity(expected_len);
    complex
        .write(&mut v, NbtEncodeOptions::JAVA_1_21_5)
        .unwrap();
    assert_eq!(expected_len, v.len());

    assert_eq!(
        nbt_parser(NbtDecodeOptions::JAVA_1_21_5)
            .parse(&v)
            .map(CowTag::into_owned),
        Ok(complex)
    );
}

#[test]
fn ban() {
    let parser = || {
        root_compound_parser(NbtDecodeOptions::JAVA_1_21_5).map(|(_, v)| {
            v.into_iter()
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect::<OwnedTag>()
        })
    };
    let ban = include_bytes!("./data/ban.dat");
    let ban = parser().parse(ban).unwrap();

    let expected_len = ban.serialized_size() as usize;
    let mut v = Vec::with_capacity(expected_len);
    ban.write(&mut v, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    assert_eq!(expected_len, v.len());

    assert_eq!(
        nbt_parser(NbtDecodeOptions::JAVA_1_21_5)
            .parse(&v)
            .map(CowTag::into_owned),
        Ok(ban)
    );
}
