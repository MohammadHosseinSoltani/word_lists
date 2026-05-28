use criterion::{black_box, criterion_group, criterion_main, Criterion};
use word_lists::*;

fn bench_get_word(c: &mut Criterion) {
    c.bench_function("get_word", |b| {
        b.iter(|| get_word(black_box("animals")))
    });
}

fn bench_get_words_non_unique(c: &mut Criterion) {
    c.bench_function("get_words_non_unique", |b| {
        b.iter(|| get_words(black_box("fruits"), black_box(10), black_box(false)))
    });
}

fn bench_get_words_unique(c: &mut Criterion) {
    c.bench_function("get_words_unique", |b| {
        b.iter(|| get_words(black_box("colors"), black_box(5), black_box(true)))
    });
}

fn bench_get_random_alias(c: &mut Criterion) {
    c.bench_function("get_random_alias", |b| {
        b.iter(|| get_random_alias(black_box("-")))
    });
}

fn bench_get_themed_alias(c: &mut Criterion) {
    c.bench_function("get_themed_alias", |b| {
        b.iter(|| get_themed_alias(black_box("nature"), black_box("_")))
    });
}

fn bench_get_premium_alias(c: &mut Criterion) {
    c.bench_function("get_premium_alias", |b| {
        b.iter(|| get_premium_alias(black_box("-"), black_box(0.7)))
    });
}

fn bench_get_alias_by_length(c: &mut Criterion) {
    c.bench_function("get_alias_by_length", |b| {
        b.iter(|| get_alias_by_length(black_box(5), black_box(".")))
    });
}

fn bench_search_word(c: &mut Criterion) {
    c.bench_function("search_word", |b| {
        b.iter(|| search_word(black_box("در")))
    });
}

fn bench_get_alias_combination_count(c: &mut Criterion) {
    c.bench_function("get_alias_combination_count", |b| {
        b.iter(|| get_alias_combination_count())
    });
}

criterion_group!(
    benches,
    bench_get_word,
    bench_get_words_non_unique,
    bench_get_words_unique,
    bench_get_random_alias,
    bench_get_themed_alias,
    bench_get_premium_alias,
    bench_get_alias_by_length,
    bench_search_word,
    bench_get_alias_combination_count,
);
criterion_main!(benches);
