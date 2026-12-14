use std::time::Instant;

// Tight loop checksum: 1,000,000 iterations of a multiply-add-mix.
// The loop only accumulates the checksum (it used to print every
// count, which measured terminal I/O instead of compute). Only the
// loop is timed. Mirrors BenchTest/gold/count.gold.

fn main() {
    let n: i64 = 1_000_000;
    let mut acc: i64 = 1;

    let start = Instant::now();
    for i in 0..n {
        acc = (acc * 1_103_515_245 + i) % 2_147_483_647;
    }
    let elapsed = start.elapsed().as_secs_f64();

    println!("count checksum={} elapsed={:.6}", acc, elapsed);
}
