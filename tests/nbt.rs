use nbt2::{nbt::parsers::compound::root_compound_parser, prelude::*};

#[test]
fn big_data() {
    let input = include_bytes!("./data/complex.dat");
    let mut parser = root_compound_parser(NbtDecodeOptions::JAVA_1_21_5);

    parser.parse(input).unwrap();
}
