use std::time::Instant;

// Mandelbrot escape-time benchmark: for each pixel of a 640 x 400
// grid over x in [-2.2, 1.0] and y in [-1.2, 1.2], iterate
// z = z*z + c from z = 0 for at most 200 steps, stopping when
// |z|^2 > 4. The checksum is the sum of all escape counts. The
// coordinate mapping and every floating-point expression are written
// identically in mandel.gold, so both sides take exactly the same
// number of steps per pixel. The whole pixel loop is timed.

fn main() {
    let width: i64 = 640;
    let height: i64 = 400;
    let max_iter: i64 = 200;
    let mut checksum: i64 = 0;

    let start = Instant::now();
    for py in 0..height {
        let cy = -1.2 + 2.4 * (py as f64 / 399.0);
        for px in 0..width {
            let cx = -2.2 + 3.2 * (px as f64 / 639.0);
            let mut zr: f64 = 0.0;
            let mut zi: f64 = 0.0;
            let mut iteration: i64 = 0;
            while iteration < max_iter && zr * zr + zi * zi <= 4.0 {
                let tmp_r = zr * zr - zi * zi + cx;
                zi = 2.0 * zr * zi + cy;
                zr = tmp_r;
                iteration += 1;
            }
            checksum += iteration;
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!("mandel checksum={} elapsed={:.6}", checksum, elapsed);
}
