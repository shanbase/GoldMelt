# nn API

Import: `import nn` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `act_forward` | `act_forward(i64, f64) -> f64` | gnn |
| `act_backward` | `act_backward(i64, f64, f64) -> f64` | gnn |
| `zero_f64` | `zero_f64([f64]) -> unit` | gnn |
| `dense_forward_into` | `dense_forward_into([f64], [f64], [f64], i64, i64, i64, [f64], [f64]) -> unit` | gnn |
| `dense_forward` | `dense_forward([f64], [f64], [f64], i64, i64, i64) -> [f64]` | gnn |
| `dense_backward` | `dense_backward([f64], [f64], [f64], [f64], [f64], i64, i64, i64, [f64], [f64], [f64]) -> unit` | gnn |
| `sgd_step` | `sgd_step([f64], [f64], f64) -> unit` | gnn |
| `init_weights` | `init_weights([f64], i64) -> unit` | gnn |
| `activation_name` | `activation_name(i64) -> str` | — |
| `sigmoid_deriv` | `sigmoid_deriv(f64) -> f64` | — |
| `tanh_deriv` | `tanh_deriv(f64) -> f64` | — |
| `relu_deriv` | `relu_deriv(f64) -> f64` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
