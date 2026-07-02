#[allow(unused_macros)]
macro_rules! run_with_check {
    ( $c: ident, $id: literal, $bench: expr, $check: expr $(,)? ) => {{
        let mut has_run = false;
        $c.bench_function($id, |b| {
            b.iter(|| {
                has_run = true;
                $bench
            });
        });
        if has_run {
            $check;
        }
    }};
}

#[allow(unused_imports)]
pub(crate) use run_with_check;
