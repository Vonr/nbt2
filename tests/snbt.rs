use nbt2::prelude::*;

#[test]
fn adversarial() {
    let input = include_str!("./data/adversarial.snbt");
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    assert_eq!(
        parser.parse(input),
        Ok(OwnedTag::Compound(vec![
            (
                "het_lists".into(),
                OwnedTag::List(OwnedList::Compound(vec![
                    OwnedTag::Byte(0).wrap(),
                    OwnedTag::Short(1).wrap(),
                    OwnedTag::Int(2).wrap(),
                    OwnedTag::Long(3).wrap(),
                    OwnedTag::Float(4.0).wrap(),
                    OwnedTag::Double(5.0).wrap(),
                ]))
            ),
            ("☃".into(), OwnedTag::String("\u{2744}".into())),
            (
                "bools".into(),
                OwnedTag::List(OwnedList::Byte(vec![1, 1, 0, 1, 0, 1]))
            ),
            ("uuid".into(), OwnedTag::IntArray(vec![0, 0, 0, 0])),
            (
                "narrow_array_elems".into(),
                OwnedTag::IntArray(vec![10, 20, 30, 40])
            ),
            (
                "not_numbers".into(),
                OwnedTag::List(OwnedList::String(vec![
                    "0".into(),
                    "1b".into(),
                    "_1E1".into()
                ]))
            )
        ]))
    );
}

#[test]
fn large() {
    let input = include_str!("./data/large.snbt");
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    parser.parse(input).expect("parse to succeed");
}

#[test]
fn ban() {
    let input = include_str!("./data/ban.snbt");
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    parser.parse(input).expect("parse to succeed");
}

#[test]
fn escaped_strings() {
    let input = include_str!("./data/escaped_strings.snbt");
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    parser.parse(input).expect("parse to succeed");
}

#[test]
fn weird_numbers() {
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    assert_eq!(parser.parse("0x1f"), Ok(OwnedTag::Int(0x1f)));
    assert_eq!(parser.parse("0x80UB"), Ok(OwnedTag::Byte(-128)));
    assert_eq!(parser.parse("0X23l"), Ok(OwnedTag::Long(35)));
    assert_eq!(parser.parse("0XFBA"), Ok(OwnedTag::Int(4026)));
    assert_eq!(parser.parse("0B11S"), Ok(OwnedTag::Short(3)));
}

#[test]
fn fuzzer_findings() {
    let mut parser = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5);

    assert_eq!(
        parser.parse("[true,1]"),
        Ok(OwnedTag::List(OwnedList::Compound(vec![
            vec![("".into(), OwnedTag::Byte(1))],
            vec![("".into(), OwnedTag::Int(1))],
        ])))
    );
}
