# math

Numbers, statistics, vectors, tensors, and a deterministic random
generator — all in one import. `math` merges the older gmath, gstats,
gvec2, gunit, gtensor, grand, and garray namespaces, which keep working
as legacy aliases.

```gold
import math

def main():
    print(math.lerp_i64(0, 10, 0.25))
    print(math.median_i64(9, 1, 5))
    print(math.dot3(1.0, 2.0, 3.0, 4.0, 5.0, 6.0))
```

Output:

```
3
5
32
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
