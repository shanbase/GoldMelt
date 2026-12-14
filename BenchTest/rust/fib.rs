use std::time::Instant;

// Naive recursive Fibonacci: fib(40) with no memoization. Only the
// fib(40) call is timed; the checksum is the result itself (102334155).
// Mirrors BenchTest/gold/fib.gold.

fn fib(n: i64) -> i64 {
    if n <= 1 {
        return n;
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    let start = Instant::now();
    let checksum = fib(40);
    let elapsed = start.elapsed().as_secs_f64();
    println!("fib checksum={} elapsed={:.6}", checksum, elapsed);
}
