use gungraun::{Dhat, prelude::*};
use nbt2::{nbt::parsers::root_compound_parser, prelude::*};
use std::hint::black_box;

fn read_str(path: &str) -> String {
    std::fs::read_to_string(path).expect("file to exist and be valid UTF-8")
}

fn read_snbt(path: &str) -> OwnedTag {
    let data = read_str(path);
    snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
        .parse(&data)
        .expect("snbt to be well formed")
}

fn read_bytes(path: &str) -> Vec<u8> {
    std::fs::read(path).expect("file to exist and be valid UTF-8")
}

fn read_nbt(path: &str) -> OwnedTag {
    let data = read_bytes(path);
    let options = NbtDecodeOptions::JAVA_1_21_5;
    nbt_parser(options)
        .map(CowTag::into_owned)
        .parse(&data)
        .expect("snbt to be well formed")
}

fn read_root(path: &str) -> OwnedTag {
    let data = read_bytes(path);
    let options = NbtDecodeOptions::JAVA_1_21_5;
    root_compound_parser(options)
        .map(|(k, v)| {
            OwnedTag::Compound(vec![(
                k.into(),
                OwnedTag::Compound(
                    v.into_iter()
                        .map(|(k, v)| (k.into(), v.into_owned()))
                        .collect(),
                ),
            )])
        })
        .parse(&data)
        .expect("snbt to be well formed")
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_str)]
fn snbt_read(value: String) -> Option<OwnedTag> {
    snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
        .parse(black_box(&value))
        .ok()
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_snbt)]
fn snbt_write(value: OwnedTag) -> String {
    format!(
        "{}",
        black_box(black_box(value).display(SnbtEncodeOptions::JAVA_1_21_5))
    )
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_snbt)]
fn snbt_write_alt(value: OwnedTag) -> String {
    format!(
        "{:#}",
        black_box(black_box(value).display(SnbtEncodeOptions::JAVA_1_21_5))
    )
}

#[library_benchmark]
#[bench::complex(args = ("../tests/data/complex.dat"), setup = read_bytes)]
fn nbt_read_untrusted(value: Vec<u8>) {
    let _ = black_box(root_compound_parser(NbtDecodeOptions::JAVA_1_21_5).parse(black_box(&value)));
}

#[library_benchmark]
#[bench::complex(args = ("../tests/data/complex.dat"), setup = read_bytes)]
fn nbt_read_trusted(value: Vec<u8>) {
    let _ = black_box(
        root_compound_parser(NbtDecodeOptions::JAVA_1_21_5.with_preallocation_max(usize::MAX))
            .parse(black_box(&value)),
    );
}

#[library_benchmark]
#[bench::complex(args = ("../tests/data/complex.dat"), setup = read_root)]
fn nbt_write(value: OwnedTag) -> Vec<u8> {
    let mut v = Vec::with_capacity(value.serialized_size() as usize);
    value.write(&mut v, NbtEncodeOptions::JAVA_1_21_5).unwrap();
    v
}

library_benchmark_group!(name = snbt_read_group, benchmarks = snbt_read);
library_benchmark_group!(
    name = snbt_write_group,
    benchmarks = [snbt_write, snbt_write_alt]
);

library_benchmark_group!(
    name = nbt_read_group,
    benchmarks = [nbt_read_untrusted, nbt_read_trusted]
);
library_benchmark_group!(name = nbt_write_group, benchmarks = nbt_write);

main!(
    config = LibraryBenchmarkConfig::default().tool(Dhat::default()),
    library_benchmark_groups = [
        snbt_read_group,
        snbt_write_group,
        nbt_read_group,
        nbt_write_group
    ]
);
