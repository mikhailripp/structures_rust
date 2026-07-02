use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use meta_mission::CharCounter;
use std::{
    error::Error, fs::File, hint::black_box, io::Read, path::Path, process::exit, time::Duration,
};

mod benches_common;
use benches_common::run_with_check;

pub fn read_into_string(filename: &str) -> Result<String, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    let result = String::from_utf8_lossy(&buf)
        .into_owned()
        .replace('\u{FFFD}', "");
    // println!("read file {} with length {}", filename, buf.len());
    Ok(result)
}

pub fn compute_sub_slice_positions(
    input: &str,
    start: usize,
    chunk_size: usize,
    n_chunks: usize,
) -> Vec<usize> {
    let mut positions = vec![start];
    for i in 1..=n_chunks {
        for j in 0..4 {
            let upper = start + i * chunk_size + j;
            if upper <= input.len() && input.is_char_boundary(upper - 1) {
                positions.push(upper);
                break;
            }
        }
    }
    positions
}

pub fn run_char_count(
    input: &str,
    stats: &mut Vec<(char, u32)>,
    positions: &[usize],
) -> Result<(), Box<dyn Error>> {
    let mut counter = CharCounter::default();
    let mut iter = positions.iter().copied().peekable();
    while let (Some(start), Some(&end)) = (iter.next(), iter.peek()) {
        stats.clear();
        let input = &input[start..end];
        counter.count_chars(input, stats).map_err(|pos| {
            format!(
                "Non-ASCII character `{}` at {}",
                input.chars().nth(pos).unwrap(),
                start + pos
            )
        })?;
    }
    Ok(())
}

pub fn get_test_data() -> String {
    let file = "benches/test_data/english.small";
    match read_into_string(file) {
        Ok(input) => input,
        Err(e) => {
            eprintln!(
                "Could not read file: {}",
                Path::new(file).canonicalize().unwrap().to_str().unwrap()
            );
            eprintln!("{}", e);
            exit(1);
        }
    }
}

fn char_count_check(input: &str, stats: &mut Vec<(char, u32)>, positions: &[usize]) {
    let &[.., start, end] = positions else {
        unreachable!();
    };
    let input = &input[start..end];
    for c_in in input.chars().filter(char::is_ascii_alphanumeric) {
        let c_in = c_in.to_ascii_lowercase();
        let count = stats
            .iter_mut()
            .find(|&&mut (c_res, count)| c_in == c_res && count > 0);
        match count {
            Some(stat) => {
                stat.1 -= 1;
            }
            None => assert!(false, "char count too small: {}", c_in),
        }
    }
    if let Some((c, _)) = stats.iter().find(|(_, count)| *count > 0) {
        assert!(false, "char count too high: {}", c);
    }
}

pub fn char_count(c: &mut Criterion) {
    let input = get_test_data();
    let mut stats: Vec<(char, u32)> = Vec::new();
    let mut group = c.benchmark_group("char_count");

    let positions = compute_sub_slice_positions(&input, 0, 50, 2000);
    group.throughput(Throughput::Bytes(50 * 2000));
    run_with_check!(
        group,
        "small",
        run_char_count(&input, &mut stats, black_box(&positions)).unwrap(),
        char_count_check(&input, &mut stats, &positions),
    );
    let positions = compute_sub_slice_positions(&input, 0, 500, 200);
    group.throughput(Throughput::Bytes(500 * 200));
    run_with_check!(
        group,
        "medium",
        run_char_count(&input, &mut stats, black_box(&positions)).unwrap(),
        char_count_check(&input, &mut stats, &positions),
    );
    let positions = compute_sub_slice_positions(&input, 0, 10000, 10);
    group.throughput(Throughput::Bytes(10000 * 10));
    run_with_check!(
        group,
        "large",
        run_char_count(&input, &mut stats, black_box(&positions)).unwrap(),
        char_count_check(&input, &mut stats, &positions),
    );
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = char_count
);
criterion_main!(benches);
