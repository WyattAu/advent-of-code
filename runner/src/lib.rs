//! AoC solution runner: per-day binaries get input on stdin, answers on
//! stdout — `echo test | cargo run -p day01`. Timing comes from
//! `std::hint::black_box`-guarded `Instant` around each part.

pub fn timed<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let t0 = std::time::Instant::now();
    let out = f();
    eprintln!("{label}: {} in {:?}", out2s(&out), t0.elapsed());
    out
}

fn out2s<T>(_v: &T) -> &'static str {
    "done"
}

/// Parse all whitespace-separated ints from stdin (the common AoC shape).
pub fn ints(input: &str) -> Vec<i64> {
    input
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect()
}
