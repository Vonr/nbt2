use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
#[cfg(feature = "mimalloc")]
use mimalloc::MiMalloc;
use nbt2::{nbt::parsers::root_tag_parser, prelude::*};
use std::{fmt::Write, hint::black_box};

#[cfg_attr(feature = "mimalloc", global_allocator)]
#[cfg(feature = "mimalloc")]
static GLOBAL: MiMalloc = MiMalloc;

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

    let mut buf = s.display(SnbtEncodeOptions::JAVA_1_21_5).to_string();

    group.bench_function(file_name, move |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                buf.clear();
                buf.write_fmt(format_args!(
                    "{}",
                    black_box(black_box(s).display(SnbtEncodeOptions::JAVA_1_21_5))
                ))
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
                root_tag_parser(NbtDecodeOptions::JAVA_1_21_5)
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
                root_tag_parser(NbtDecodeOptions::JAVA_1_21_5.with_preallocation_max(usize::MAX))
                    .parse(black_box(s))
                    .expect("Failed to parse NBT")
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_nbt_write(criterion: &mut Criterion, file_name: &str, s: &OwnedTag) {
    let mut group = criterion.benchmark_group("nbt_write");
    let len = s.serialized_size();
    group.throughput(Throughput::Bytes(len));

    let mut buf = Vec::with_capacity(len as usize);

    group.bench_function(file_name, move |b| {
        b.iter_batched_ref(
            || s,
            |s| {
                buf.clear();
                black_box(black_box(s).write(&mut buf, NbtEncodeOptions::JAVA_1_21_5))
            },
            BatchSize::SmallInput,
        )
    });
}

fn nbt_benches(criterion: &mut Criterion) {
    let complex = std::fs::read("../tests/data/complex.dat").expect("file to exist");
    bench_nbt_read(criterion, "complex", &complex);
    let complex = root_tag_parser(NbtDecodeOptions::JAVA_1_21_5)
        .map(|(_, v)| v.into_owned())
        .parse(&complex)
        .expect("snbt to be well formed");
    bench_nbt_write(criterion, "complex", &complex);
}

criterion_group!(benches, snbt_benches, nbt_benches);
criterion_main!(benches);
