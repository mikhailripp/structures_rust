use meta_mission::CharCounter;

fn count_and_check_no_err(counter: &mut CharCounter, stats: &mut Vec<(char, u32)>, input: &str) {
    counter
        .count_chars(input, stats)
        .expect("Returned error, but all contained chars are ASCII!");
}

#[test]
fn basic_count() {
    let mut counter: CharCounter = Default::default();
    let mut stats: Vec<(char, u32)> = Vec::new();

    count_and_check_no_err(&mut counter, &mut stats, "");
    assert_eq!(stats, vec![]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "abcd");
    assert_eq!(stats, vec![('a', 1), ('b', 1), ('c', 1), ('d', 1)]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "bbbabbb");
    assert_eq!(stats, vec![('a', 1), ('b', 6)]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "zccaaa");
    assert_eq!(stats, vec![('z', 1), ('c', 2), ('a', 3)]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "c0c11a1aa1999");
    assert_eq!(
        stats,
        vec![('0', 1), ('c', 2), ('9', 3), ('a', 3), ('1', 4)]
    );
    stats.clear();
}

#[test]
fn lower_upper_case() {
    let mut counter: CharCounter = Default::default();
    let mut stats: Vec<(char, u32)> = Vec::new();

    count_and_check_no_err(&mut counter, &mut stats, "ABCDZ");
    assert_eq!(
        stats,
        vec![('a', 1), ('b', 1), ('c', 1), ('d', 1), ('z', 1)]
    );
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "caAbBCC");
    assert_eq!(stats, vec![('a', 2), ('b', 2), ('c', 3)]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "Beispiel");
    assert_eq!(
        stats,
        vec![('b', 1), ('l', 1), ('p', 1), ('s', 1), ('e', 2), ('i', 2)]
    );
    stats.clear();
}

#[test]
fn with_ignored_chars() {
    let mut counter: CharCounter = Default::default();
    let mut stats: Vec<(char, u32)> = Vec::new();

    count_and_check_no_err(&mut counter, &mut stats, "/:@[`{");
    assert_eq!(stats, vec![]);
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "a b/c:d@e[f`g{}");
    assert_eq!(
        stats,
        vec![
            ('a', 1),
            ('b', 1),
            ('c', 1),
            ('d', 1),
            ('e', 1),
            ('f', 1),
            ('g', 1)
        ]
    );
    stats.clear();

    let bytes = [0_u8, 31_u8, 'X' as u8, 127_u8];
    count_and_check_no_err(
        &mut counter,
        &mut stats,
        std::str::from_utf8(&bytes).unwrap(),
    );
    assert_eq!(stats, vec![('x', 1)]);
    stats.clear();
}

#[test]
fn reports_error() {
    let mut counter: CharCounter = Default::default();
    let mut stats: Vec<(char, u32)> = Vec::new();

    let err_index = counter
        .count_chars("ähm", &mut stats)
        .expect_err("Non-ASCII char should have returned an error!");
    assert_eq!(err_index, 0);
    assert!(stats.is_empty());
    stats.clear();

    let err_index = counter
        .count_chars("a§a", &mut stats)
        .expect_err("Non-ASCII char should have returned an error!");
    assert_eq!(err_index, 1);
    assert!(stats.is_empty());
    stats.clear();

    let err_index = counter
        .count_chars("€", &mut stats)
        .expect_err("Non-ASCII char should have returned an error!");
    assert_eq!(err_index, 0);
    assert!(stats.is_empty());
    stats.clear();

    let err_index = counter
        .count_chars("abcd ö", &mut stats)
        .expect_err("Non-ASCII char should have returned an error!");
    assert_eq!(err_index, 5);
    assert!(stats.is_empty());
    stats.clear();

    let err_index = counter
        .count_chars("abcd öüä", &mut stats)
        .expect_err("Non-ASCII char should have returned an error!");
    assert_eq!(err_index, 5);
    assert!(stats.is_empty());
    stats.clear();

    count_and_check_no_err(&mut counter, &mut stats, "abcd");
    assert!(!stats.is_empty());
    stats.clear();
}
