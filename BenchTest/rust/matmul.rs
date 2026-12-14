use std::time::Instant;

// CPU matrix multiplication benchmark: C = A * B for flat row-major
// i64 matrices of size 500 x 500. Mirrors BenchTest/gold/matmul.gold:
//
//   A[i] = (i * 31 + 7) % 89      B[i] = (i * 17 + 3) % 83
//
// The i-k-j order keeps the inner loop streaming over B rows. Filling
// A and B and zeroing C all happen before the timer; only the matmul
// is timed. The checksum is the sum of every element of C.

fn matmul(n: usize, a: &[i64], b: &[i64], c: &mut [i64]) {
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            for j in 0..n {
                c[i * n + j] += aik * b[k * n + j];
            }
        }
    }
}

fn main() {
    let n: usize = 500;
    let total = n * n;
    let mut a = vec![0i64; total];
    let mut b = vec![0i64; total];
    for i in 0..total {
        a[i] = (i as i64 * 31 + 7) % 89;
        b[i] = (i as i64 * 17 + 3) % 83;
    }
    let mut c = vec![0i64; total];

    c.fill(0);
    let start = Instant::now();
    matmul(n, &a, &b, &mut c);
    let elapsed = start.elapsed().as_secs_f64();
    let sum: i64 = c.iter().sum();
    println!("matmul checksum={} elapsed={:.6}", sum, elapsed);
}
