use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use nbt2::prelude::*;
use std::hint::black_box;

fn bench_snbt_read(criterion: &mut Criterion, file_name: &str, s: &str) {
    let mut group = criterion.benchmark_group("snbt_read");
    group.throughput(Throughput::Bytes(s.len() as u64));

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
                    .parse(black_box(s))
                    .expect("Failed to parse NBT")
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_snbt_write(criterion: &mut Criterion, file_name: &str, s: &OwnedTag) {
    let mut group = criterion.benchmark_group("snbt_write");
    group.throughput(Throughput::Bytes(
        format!("{}", s.display(SnbtEncodeOptions::JAVA_1_21_5)).len() as u64,
    ));

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                black_box(
                    black_box(s)
                        .display(SnbtEncodeOptions::JAVA_1_21_5)
                        .to_string(),
                )
            },
            BatchSize::SmallInput,
        )
    });
}

fn snbt_benches(criterion: &mut Criterion) {
    let large = std::fs::read_to_string("../tests/data/large.snbt")
        .expect("file to exist and be valid UTF-8");
    bench_snbt_read(criterion, "large", &large);
    let large = snbt_parser(SnbtDecodeOptions::JAVA_1_21_5)
        .parse(&large)
        .expect("snbt to be well formed");
    bench_snbt_write(criterion, "large", &large);
}

fn bench_nbt_read(criterion: &mut Criterion, file_name: &str, s: &[u8]) {
    let mut untrusted = criterion.benchmark_group("nbt_read/untrusted");
    untrusted.throughput(Throughput::Bytes(s.len() as u64));

    untrusted.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                nbt2::nbt::parsers::compound::root_compound_parser(NbtDecodeOptions::JAVA_1_21_5)
                    .parse(black_box(s))
                    .expect("Failed to parse NBT")
            },
            BatchSize::SmallInput,
        )
    });

    drop(untrusted);

    let mut trusted = criterion.benchmark_group("nbt_read/trusted");
    trusted.throughput(Throughput::Bytes(s.len() as u64));

    trusted.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                nbt2::nbt::parsers::compound::root_compound_parser(
                    NbtDecodeOptions::JAVA_1_21_5.with_preallocation_max(usize::MAX),
                )
                .parse(black_box(s))
                .expect("Failed to parse NBT")
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_nbt_write(criterion: &mut Criterion, file_name: &str, s: &OwnedTag) {
    let mut group = criterion.benchmark_group("nbt_write");
    group.throughput(Throughput::Bytes(s.serialized_size()));

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || (s, Vec::with_capacity(s.serialized_size() as usize)),
            |(s, v)| black_box(black_box(s).write(v, NbtEncodeOptions::JAVA_1_21_5)),
            BatchSize::SmallInput,
        )
    });
}

fn nbt_benches(criterion: &mut Criterion) {
    let complex = std::fs::read("../tests/data/complex.dat").expect("file to exist");
    bench_nbt_read(criterion, "complex", &complex);
    let complex = nbt2::nbt::parsers::compound::root_compound_parser(NbtDecodeOptions::JAVA_1_21_5)
        .map(|(_, v)| {
            v.into_iter()
                .map(|(k, v)| (k.into(), v.into_owned()))
                .collect()
        })
        .parse(&complex)
        .expect("snbt to be well formed");
    bench_nbt_write(criterion, "complex", &complex);
}

criterion_group!(benches, snbt_benches, nbt_benches);
criterion_main!(benches);
