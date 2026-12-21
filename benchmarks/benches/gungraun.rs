use gungraun::{Dhat, prelude::*};
use nbt2::prelude::*;
use std::hint::black_box;

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).expect("file to exist and be valid UTF-8")
}

fn read_file_to_nbt(path: &str) -> OwnedTag {
    let data = read_file(path);
    snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
        .parse(&data)
        .expect("snbt to be well formed")
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_file)]
fn read(value: String) -> Option<OwnedTag> {
    snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
        .parse(black_box(&value))
        .ok()
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_file_to_nbt)]
fn write(value: OwnedTag) -> String {
    format!(
        "{}",
        black_box(black_box(value).display(SnbtEncodeOptions::JAVA_1_21_5))
    )
}

#[library_benchmark]
#[bench::large(args = ("../tests/data/large.snbt"), setup = read_file_to_nbt)]
fn write_alt(value: OwnedTag) -> String {
    format!(
        "{:#}",
        black_box(black_box(value).display(SnbtEncodeOptions::JAVA_1_21_5))
    )
}

library_benchmark_group!(name = read_group, benchmarks = read);
library_benchmark_group!(name = write_group, benchmarks = [write, write_alt]);

main!(
    config = LibraryBenchmarkConfig::default().tool(Dhat::default()),
    library_benchmark_groups = [read_group, write_group]
);
