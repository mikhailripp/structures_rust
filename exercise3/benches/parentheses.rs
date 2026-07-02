use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use flate2::read::GzDecoder;
use meta_mission::ParenthesesMatcher;
use rand::{RngExt, SeedableRng};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine;
use std::{fs::File, hint::black_box, io::Read, time::Duration};

mod benches_common;

const OPENS: [char; 3] = ['(', '[', '{'];
const CLOSES: [char; 3] = [')', ']', '}'];

fn random_filler(rng: &mut RngEngine) -> char {
    let codepoint = rng.random_range(' ' as u8..='~' as u8) as char;
    match codepoint {
        '(' | ')' | '[' | ']' | '{' | '}' => (codepoint as u8 - 4u8) as char,
        '\0'..'\x19' => unreachable!(),
        _ => codepoint,
    }
}

fn generate_balanced(seed: u64, len: u64, open_pct: u32, close_pct: u32) -> String {
    let mut rng = RngEngine::seed_from_u64(seed);
    let mut stack: Vec<usize> = Vec::new();
    let mut out = String::with_capacity(len as usize);

    while out.len() - stack.len() < len as usize {
        let choice = rng.random_range(0u32..100);
        if choice < open_pct {
            let k = rng.random_range(0..OPENS.len());
            stack.push(k);
            out.push(OPENS[k]);
        } else if choice < open_pct + close_pct
            && let Some(k) = stack.pop()
        {
            out.push(CLOSES[k]);
        } else {
            out.push(random_filler(&mut rng));
        }
    }
    while let Some(k) = stack.pop() {
        out.push(CLOSES[k]);
    }
    out
}

fn generate_nested(seed: u64, len: u64) -> String {
    assert!(len % 2 == 0);
    let depth = (len / 2) as usize;
    let mut rng = RngEngine::seed_from_u64(seed);
    let mut stack: Vec<usize> = Vec::with_capacity(depth);
    let mut out = String::with_capacity(len as usize);
    for _ in 0..depth {
        let k = rng.random_range(0..OPENS.len());
        stack.push(k);
        out.push(OPENS[k]);
    }
    while let Some(k) = stack.pop() {
        out.push(CLOSES[k]);
    }
    out
}

fn generate_few_parens(seed: u64, len: u64) -> String {
    assert!(len >= 2);
    let mut rng = RngEngine::seed_from_u64(seed);
    let mut out = String::with_capacity(len as usize);
    out.push('(');
    for _ in 2..len {
        out.push(random_filler(&mut rng));
    }
    out.push(')');
    out
}

fn generate_pairs_tight(seed: u64, len: u64) -> String {
    let len = len as usize;
    let mut rng = RngEngine::seed_from_u64(seed);
    let mut out = String::with_capacity(len);
    while out.len() + 2 <= len {
        let gap = rng.random_range(0..4).min(len - out.len() - 2);
        for _ in 0..gap {
            out.push(random_filler(&mut rng));
        }
        let k = rng.random_range(0..OPENS.len());
        out.push(OPENS[k]);
        out.push(CLOSES[k]);
    }
    while out.len() < len {
        out.push(random_filler(&mut rng));
    }
    out
}

pub fn parentheses(c: &mut Criterion) {
    let mut matcher = ParenthesesMatcher::default();

    let mut group = c.benchmark_group("parentheses");

    let generators: Vec<(&str, fn(u64, u64) -> String, fn(&str) -> Result<(), usize>)> = vec![
        (
            "balanced_neutral",
            |s, l| generate_balanced(s, l, 28, 28),
            |_| Ok(()),
        ),
        (
            "balanced_sparse",
            |s, l| generate_balanced(s, l, 8, 8),
            |_| Ok(()),
        ),
        ("balanced_nested", generate_nested, |_| Ok(())),
        ("pairs_tight", generate_pairs_tight, |_| Ok(())),
        ("few_parens", generate_few_parens, |_| Ok(())),
        (
            "broken_end",
            |seed: u64, size: u64| {
                let mut s = generate_nested(seed, size);
                s.push('}');
                s
            },
            |i| Err(i.len() - 1),
        ),
    ];

    for (name, f, check) in generators.iter() {
        for pow in [15, 25].iter() {
            let size = 1u64 << pow;
            group.throughput(Throughput::Bytes(size));
            let input = f(1337 * pow, size);
            assert!(black_box(matcher.check(black_box(&input))) == check(&input));
            group.bench_with_input(BenchmarkId::new(name.to_string(), pow), &input, |b, i| {
                b.iter(|| black_box(matcher.check(black_box(i))))
            });
        }
    }

    group.finish();
}

fn load_kernel_source() -> String {
    let path = "benches/test_data/linux-kernel-source.txt.gz";
    let file = File::open(&path).expect("failed to open file (linux-kernel-source)");
    let mut decoder = GzDecoder::new(file);
    let mut decompressed_bytes = Vec::new();
    decoder
        .read_to_end(&mut decompressed_bytes)
        .expect("failed to decompress gzip data");
    String::from_utf8(decompressed_bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

pub fn realworld(c: &mut Criterion) {
    let mut matcher = ParenthesesMatcher::default();
    let source = load_kernel_source();

    let mut group = c.benchmark_group("parentheses");
    group.throughput(Throughput::Bytes(source.len() as u64));
    // The assert doubles as the result sink and verifies the source is balanced.
    group.bench_function("linux_kernel", |b| {
        b.iter(|| assert_eq!(matcher.check(black_box(&source)), Ok(())))
    });
    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = parentheses
);
criterion_group!(
    name = realworld_benches;
    // criterion enforces a minimum of 10 samples.
    config = Criterion::default().sample_size(10).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(10));
    targets = realworld
);
criterion_main!(benches, realworld_benches);
