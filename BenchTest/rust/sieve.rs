use std::time::Instant;

// Sieve of Eratosthenes up to 10,000,000. The whole sieve() call is
// timed on both sides, including its prime table allocation and the
// final counting pass. The checksum packs both answers into one
// value: prime_count * 1000000007 + prime_sum. Mirrors
// BenchTest/gold/sieve.gold.

fn sieve(n: usize) -> (i64, i64) {
    let mut prime = vec![1u8; n + 1];
    prime[0] = 0;
    prime[1] = 0;
    let mut p = 2usize;
    while p * p <= n {
        if prime[p] != 0 {
            let mut multiple = p * p;
            while multiple <= n {
                prime[multiple] = 0;
                multiple += p;
            }
        }
        p += 1;
    }
    let mut count = 0i64;
    let mut sum = 0i64;
    for (i, &is_prime) in prime.iter().enumerate().skip(2) {
        if is_prime != 0 { count += 1; sum += i as i64; }
    }
    (count, sum)
}

fn main() {
    let start = Instant::now();
    let (count, sum) = sieve(10_000_000);
    let elapsed = start.elapsed().as_secs_f64();
    let checksum = count * 1_000_000_007 + sum;
    println!("sieve checksum={} elapsed={:.6}", checksum, elapsed);
}
