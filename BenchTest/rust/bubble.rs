use std::time::Instant;

// Bubble sort of 5000 reverse-sorted values (5000 down to 1), the
// worst case for adjacent-swap sorting. Building the input happens
// before the timer on both sides; only the sort is timed. The
// checksum is the position-weighted sum after sorting, which also
// verifies the resulting order. Mirrors BenchTest/gold/bubble.gold.

fn main() {
    let mut values: Vec<i64> = (1..=5000).rev().collect();
    let n = values.len() as i64;

    let start = Instant::now();

    let mut i = 0;
    while i < n - 1 {
        let mut j = 0;
        while j < n - i - 1 {
            let ju = j as usize;
            if values[ju] > values[ju + 1] {
                let temp = values[ju];
                values[ju] = values[ju + 1];
                values[ju + 1] = temp;
            }
            j += 1;
        }
        i += 1;
    }

    let elapsed = start.elapsed().as_secs_f64();

    let mut checksum: i64 = 0;
    for (k, &value) in values.iter().enumerate() {
        checksum += (k as i64 + 1) * value;
    }
    println!("bubble checksum={} elapsed={:.6}", checksum, elapsed);
}
