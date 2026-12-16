# math API

Import: `import math` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `abs_i64` | `abs_i64(i64) -> i64` | gmath |
| `min_i64` | `min_i64(i64, i64) -> i64` | gmath |
| `max_i64` | `max_i64(i64, i64) -> i64` | gmath |
| `clamp_i64` | `clamp_i64(i64, i64, i64) -> i64` | gmath |
| `abs_f64` | `abs_f64(f64) -> f64` | gmath |
| `lerp` | `lerp(f64, f64, f64) -> f64` | gmath |
| `relu` | `relu(f64) -> f64` | gmath |
| `relu_grad` | `relu_grad(f64) -> f64` | gmath |
| `softmax` | `softmax([f64]) -> [f64]` | gmath |
| `normalize` | `normalize([f64]) -> [f64]` | gmath |
| `mse` | `mse([f64], [f64]) -> f64` | gmath |
| `mse_grad` | `mse_grad([f64], [f64], [f64]) -> unit` | gmath |
| `mean2` | `mean2(f64, f64) -> f64` | gstats |
| `median3` | `median3(f64, f64, f64) -> f64` | gstats |
| `percent` | `percent(f64, f64) -> f64` | gstats |
| `dot2` | `dot2(f64, f64, f64, f64) -> f64` | gvec2 |
| `length_squared2` | `length_squared2(f64, f64) -> f64` | gvec2 |
| `distance_squared2` | `distance_squared2(f64, f64, f64, f64) -> f64` | gvec2 |
| `length2` | `length2(f64, f64) -> f64` | gvec2 |
| `distance2` | `distance2(f64, f64, f64, f64) -> f64` | gvec2 |
| `normalize_x2` | `normalize_x2(f64, f64) -> f64` | gvec2 |
| `normalize_y2` | `normalize_y2(f64, f64) -> f64` | gvec2 |
| `celsius_to_fahrenheit` | `celsius_to_fahrenheit(f64) -> f64` | gunit |
| `fahrenheit_to_celsius` | `fahrenheit_to_celsius(f64) -> f64` | gunit |
| `kilometers_to_miles` | `kilometers_to_miles(f64) -> f64` | gunit |
| `miles_to_kilometers` | `miles_to_kilometers(f64) -> f64` | gunit |
| `degrees_to_radians` | `degrees_to_radians(f64) -> f64` | gunit |
| `radians_to_degrees` | `radians_to_degrees(f64) -> f64` | gunit |
| `zeros_f64` | `zeros_f64(i64) -> [f64]` | gtensor |
| `fill_f64` | `fill_f64([f64], f64) -> unit` | gtensor |
| `identity_f64` | `identity_f64(i64) -> [f64]` | gtensor |
| `matmul` | `matmul([f64], i64, i64, [f64], i64) -> [f64]` | gtensor |
| `transpose` | `transpose([f64], i64, i64) -> [f64]` | gtensor |
| `multiply` | `multiply([f64], [f64]) -> [f64]` | gtensor |
| `sum` | `sum([f64]) -> f64` | gtensor |
| `seed` | `seed(i64) -> unit` | grand |
| `next_f64` | `next_f64() -> f64` | grand |
| `below` | `below(i64) -> i64` | grand |
| `between` | `between(i64, i64) -> i64` | grand |
| `range_f64` | `range_f64(f64, f64) -> f64` | grand |
| `chance` | `chance(f64) -> bool` | grand |
| `next_bool` | `next_bool() -> bool` | grand |
| `fill_f64` | `fill_f64([f64], f64, f64) -> unit` | grand |
| `shuffle_i64` | `shuffle_i64([i64]) -> unit` | grand |
| `fill_random_f64` | `fill_random_f64([f64], f64, f64) -> unit` | — |
| `sum_i64` | `sum_i64([i64]) -> i64` | garray |
| `sum_f64` | `sum_f64([f64]) -> f64` | garray |
| `mean_f64` | `mean_f64([f64]) -> f64` | garray |
| `dot_f64` | `dot_f64([f64], [f64]) -> f64` | garray |
| `add_f64` | `add_f64([f64], [f64], [f64]) -> unit` | garray |
| `scale_f64` | `scale_f64([f64], f64) -> unit` | garray |
| `max_i64` | `max_i64([i64]) -> i64` | garray |
| `max_of_i64` | `max_of_i64([i64]) -> i64` | — |
| `median_f64` | `median_f64([f64]) -> f64` | — |
| `variance_f64` | `variance_f64([f64]) -> f64` | — |
| `stddev_f64` | `stddev_f64([f64]) -> f64` | — |
| `clamp_f64` | `clamp_f64(f64, f64, f64) -> f64` | — |
| `gcd_i64` | `gcd_i64(i64, i64) -> i64` | — |
| `sign_i64` | `sign_i64(i64) -> i64` | — |
| `lerp_i64` | `lerp_i64(i64, i64, f64) -> i64` | — |
| `median_i64` | `median_i64(i64, i64, i64) -> i64` | — |
| `product_i64` | `product_i64([i64]) -> i64` | — |
| `product_f64` | `product_f64([f64]) -> f64` | — |
| `dot3` | `dot3(f64, f64, f64, f64, f64, f64) -> f64` | — |
| `length3` | `length3(f64, f64, f64) -> f64` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
