use nbt2::{nbt::parsers::root_tag_parser, prelude::*};

#[test]
fn complex() {
    let parser = || root_tag_parser(NbtDecodeOptions::JAVA_1_21_5).map(|(_, v)| v.into_owned());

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
    let parser = || root_tag_parser(NbtDecodeOptions::JAVA_1_21_5).map(|(_, v)| v.into_owned());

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

#[test]
fn escaped_strings() {
    let parser = || root_tag_parser(NbtDecodeOptions::JAVA_1_21_5).map(|(_, v)| v.into_owned());

    let escaped_strings = include_bytes!("./data/escaped_strings.dat");
    let escaped_strings = parser().parse(escaped_strings).unwrap();

    let expected_len = escaped_strings.serialized_size() as usize;
    let mut v = Vec::with_capacity(expected_len);
    escaped_strings
        .write(&mut v, NbtEncodeOptions::JAVA_1_21_5)
        .unwrap();
    assert_eq!(expected_len, v.len());

    assert_eq!(
        nbt_parser(NbtDecodeOptions::JAVA_1_21_5)
            .parse(&v)
            .map(CowTag::into_owned),
        Ok(escaped_strings)
    );
}
