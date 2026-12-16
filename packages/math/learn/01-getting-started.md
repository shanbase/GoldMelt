# Lesson 1: math without the headache

You already know the builtins `abs`, `min`, and `max`. The `math`
package adds the rest of everyday number work: interpolation,
medians, products, and 2D/3D vector helpers.

Run this as a project (or a standalone file) with `melt run`:

```gold
import math

def main():
    print(math.lerp(0.0, 10.0, 0.25))
    print(math.lerp_i64(0, 10, 0.25))
    print(math.median_i64(9, 1, 5))
    print(math.product_i64([2, 3, 4]))
    print(math.length3(3.0, 4.0, 12.0))
    print(math.clamp_i64(99, 0, 10))
```

Output:

```
2.5
3
5
24
13
10
```

Things to notice:

- `lerp` moves a fraction of the way from start to finish;
  `lerp_i64` is the whole-number version and rounds.
- `product_i64([2, 3, 4])` multiplies a whole array (empty array = 1).
- Vectors are just numbers: `dot3` and `length3` take coordinates
  directly, no vector type needed.

Next: the full list is in [../doc/API.md](../doc/API.md).
