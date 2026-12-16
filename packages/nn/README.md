# nn

Neural-network building blocks on flat `[f64]` arrays: activation
functions (linear/tanh/sigmoid/relu by code), dense-layer forward and
backward passes, SGD steps, and weight initialisation. See
`examples/xor.gold` for a complete tiny network.

```gold
import nn

def main():
    print(nn.sigmoid_deriv(0.0))
    print(nn.tanh_deriv(0.0))
    print(nn.relu_deriv(-1.0))
```

Output:

```
0.25
1
0
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
