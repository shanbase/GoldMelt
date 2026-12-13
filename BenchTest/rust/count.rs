use std::time::Instant;

fn main() {
    let n: i64 = 1_000_000;
    let mut acc: i64 = 1;

    let start = Instant::now();
    for i in 0..n {
        println!("{}", i + 1);
        acc = (acc * 1_103_515_245 + i) % 2_147_483_647;
    }
    let elapsed = start.elapsed().as_secs_f64();

    println!("Finished in {:.6} seconds", elapsed);
    println!("checksum: {}", acc);
}
