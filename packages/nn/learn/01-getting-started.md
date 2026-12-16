# Lesson 1: activations and their slopes

A dense layer computes `z = W*x + b`, then squeezes it through an
activation. Backpropagation needs each activation's derivative, which
is what the `_deriv` helpers give you directly from the pre-activation
value `x`:

```gold
import nn

def main():
    print(nn.act_forward(1, 0.0))
    print(nn.sigmoid_deriv(0.0))
    print(nn.tanh_deriv(0.0))
    print(nn.relu_deriv(2.0))
    print(nn.activation_name(3))
```

Output:

```
0
0.25
1
1
relu
```

Things to notice:

- Activation codes: 0 linear, 1 tanh, 2 sigmoid, 3 relu;
  `activation_name` translates a code back to its name.
- Derivatives are taken at the pre-activation `x` (unlike
  `act_backward`, which also takes the already-activated `y`).

Next: [../doc/API.md](../doc/API.md), and `examples/xor.gold` for a
full training loop.
