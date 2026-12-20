use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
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

fn bench_read(criterion: &mut Criterion, file_name: &str, s: String) {
    let mut group = criterion.benchmark_group("read");
    group.throughput(Throughput::Bytes(s.len() as u64));

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || &s,
            |s| {
                snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
                    .parse(black_box(s))
                    .expect("Failed to parse NBT")
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_write(criterion: &mut Criterion, file_name: &str, s: OwnedTag) {
    let mut group = criterion.benchmark_group("write");

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || &s,
            |s| {
                format!(
                    "{}",
                    black_box(black_box(s).display(SnbtEncodeOptions::JAVA_1_21_5))
                )
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark(criterion: &mut Criterion) {
    let large = read_file("../tests/data/large.snbt");
    bench_read(criterion, "large", large.clone());
    let large = read_file_to_nbt("../tests/data/large.snbt");
    bench_write(criterion, "large", large.clone());
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
