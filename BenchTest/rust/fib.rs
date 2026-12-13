use std::time::Instant;

fn fib(n: i64) -> i64 {
    if n <= 1 {
        return n;
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    let mut n: i64 = 30;
    while n <= 40 {
        for _ in 0..5 {
            let start = Instant::now();
            let result = fib(n);
            let elapsed = start.elapsed().as_secs_f64();
            println!("{} {} {:.9}", n, result, elapsed);
        }
        n += 2;
    }
}
