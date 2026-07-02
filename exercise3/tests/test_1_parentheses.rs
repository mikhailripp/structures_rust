use meta_mission::ParenthesesMatcher;
use rand::{Rng, RngExt, SeedableRng, distr::Uniform};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine;

fn check(s: &str) -> Result<(), usize> {
    ParenthesesMatcher::default().check(s)
}

#[test]
fn basic_good() {
    assert_eq!(check(""), Ok(()));
    assert_eq!(check("foo"), Ok(()));
    assert_eq!(check(&"abc".repeat(100)), Ok(()));
    assert_eq!(check("()"), Ok(()));
    assert_eq!(check(&"()[]".repeat(100)), Ok(()));
    assert_eq!(check("()[foo]bar{}()"), Ok(()));
    assert_eq!(check("z(z())a"), Ok(()));
    assert_eq!(check("[[]]z"), Ok(()));
    assert_eq!(check("x(x[12(3)455{}])"), Ok(()));
}

#[test]
fn basic_bad() {
    assert_eq!(check("("), Err(1));
    assert_eq!(check(")"), Err(0));
    assert_eq!(check("]"), Err(0));
    assert_eq!(check("(]"), Err(1));
    assert_eq!(check("[({}])"), Err(4));
    assert_eq!(check("[]((({([]()[[{}]])})))[{]}"), Err(24));
    assert_eq!(check(&"(".repeat(100)), Err(100));
    assert_eq!(check("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa("), Err(35));
}

#[test]
fn empty_and_filler_only() {
    assert_eq!(check(""), Ok(()));
    assert_eq!(check(" "), Ok(()));
    assert_eq!(check(&"x".repeat(1000)), Ok(()));
    assert_eq!(check(&" y .".repeat(500)), Ok(()));
}

#[test]
fn long_balanced_multi_chunk() {
    assert_eq!(check(&"()".repeat(1000)), Ok(()));
    assert_eq!(check(&"([{}])".repeat(500)), Ok(()));
    assert_eq!(check(&"() [] {} ".repeat(200)), Ok(()));
    assert_eq!(check(&"a(b[c{d}e]f)g".repeat(200)), Ok(()));
}

#[test]
fn deep_nesting() {
    for n in [33usize, 64, 1000] {
        let balanced = format!("{}{}", "(".repeat(n), ")".repeat(n));
        assert_eq!(check(&balanced), Ok(()), "n={n}");

        let dangling = "[".repeat(n);
        assert_eq!(check(&dangling), Err(n), "n={n}");

        let wrong = format!("{}){}", "{".repeat(n), "}".repeat(n - 1));
        assert_eq!(check(&wrong), Err(n), "n={n}");
    }
}

#[test]
fn dense_single_corruption() {
    for &p in &[1usize, 3, 31, 33, 63, 65, 99] {
        let mut s = "()".repeat(100);
        s.replace_range(p..p + 1, "]");
        assert_eq!(check(&s), Err(p), "corrupt at {p}");
    }
}

#[test]
fn error_position_across_chunks() {
    for pad in 0..80 {
        let s = format!("{}()()]", "x".repeat(pad));
        assert_eq!(check(&s), Err(pad + 4), "pad={pad}");
    }
}

#[test]
fn alignment_invariance() {
    let balanced = "([{}])".repeat(12);
    let dangling = "(".repeat(40);
    let late_mismatch = format!("{}]", "()".repeat(20));
    let deep_mismatch = format!("{}){}", "[".repeat(30), "]".repeat(29));

    let cases: [(&str, Result<(), usize>); 4] = [
        (&balanced, Ok(())),
        (&dangling, Err(40)),
        (&late_mismatch, Err(40)),
        (&deep_mismatch, Err(30)),
    ];
    for (body, base) in cases {
        for pad in 0..64 {
            let s = format!("{}{}", " ".repeat(pad), body);
            let want = base.map_err(|e| e + pad);
            assert_eq!(check(&s), want, "pad={pad} body={body:?}");
        }
    }
}

#[test]
fn matcher_reuse_resets_state() {
    let mut m = ParenthesesMatcher::default();
    assert_eq!(m.check("((("), Err(3));
    assert_eq!(m.check("()"), Ok(()));
    assert_eq!(m.check(")"), Err(0));
    assert_eq!(m.check(&"([{}])".repeat(50)), Ok(()));
    assert_eq!(m.check("(]"), Err(1));
    assert_eq!(m.check(""), Ok(()));
    assert_eq!(m.check(&"(".repeat(200)), Err(200));
    assert_eq!(m.check(&"()".repeat(200)), Ok(()));
}

fn gen_balanced(rng: &mut impl Rng, target: usize) -> String {
    const UNITS: [&str; 12] = [
        "()", "[]", "{}", "(())", "[[]]", "{{}}", "([{}])", "{[()]}", "x", " ", "ab", "()[]{}",
    ];
    let op_distr = Uniform::<u8>::new(0, 8).unwrap();
    let unit_distr = Uniform::<usize>::new(0, UNITS.len()).unwrap();
    let mut s = String::new();
    while s.len() < target {
        match rng.sample(op_distr) {
            0 if !s.is_empty() => s = format!("({})", s),
            1 if !s.is_empty() => s = format!("[{}]", s),
            2 if !s.is_empty() => s = format!("{{{}}}", s),
            _ => s.push_str(UNITS[rng.sample(unit_distr)]),
        }
    }
    s
}

#[test]
fn randomized_constructed_inputs() {
    let mut engine = RngEngine::seed_from_u64(1337);
    let len_distr = Uniform::<usize>::new(0, 400).unwrap();
    let mut m = ParenthesesMatcher::default();

    for _ in 0..20_000 {
        let target = engine.sample(len_distr);
        let s = gen_balanced(&mut engine, target);

        // balanced by construction
        assert_eq!(m.check(&s), Ok(()), "balanced: {s:?}");

        let opened = format!("{s}(");
        assert_eq!(m.check(&opened), Err(opened.len()), "dangling: {opened:?}");

        let closed = format!("){s}");
        assert_eq!(m.check(&closed), Err(0), "leading closer: {closed:?}");

        let bytes = s.as_bytes();
        if let Some(p) = (0..bytes.len())
            .rev()
            .find(|&i| matches!(bytes[i], b')' | b']' | b'}'))
        {
            let mut c = s.clone().into_bytes();
            c[p] = if c[p] == b')' { b']' } else { b')' };
            let corrupted = String::from_utf8(c).unwrap();
            assert_eq!(m.check(&corrupted), Err(p), "corrupted: {corrupted:?}");
        }
    }
}
