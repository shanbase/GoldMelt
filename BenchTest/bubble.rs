use std::time::Instant;

fn main() {
    // Reverse-sorted input: 5000 down to 1 (worst case for bubble sort).
    let mut values: Vec<i64> = (1..=5000).rev().collect();
    let n = values.len() as i64;

    println!("Sorting...");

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

    let mut sorted = true;
    let mut k = 1;
    while k < n {
        if values[(k - 1) as usize] > values[k as usize] {
            sorted = false;
        }
        k += 1;
    }

    println!("Finished sorting:");
    println!("{}", n);
    println!("{}", values[0]);
    println!("{}", values[(n - 1) as usize]);
    println!("Sorted correctly:");
    println!("{}", sorted);
    println!("Elapsed seconds:");
    println!("{}", elapsed);
}
