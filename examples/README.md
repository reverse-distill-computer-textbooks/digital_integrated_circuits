# Paired circuit models

Run the dependency-free labs with Python 3.8+ and stable Rust (edition 2021) from the repo root:

```sh
python3 examples/python/07-arithmetic.py
rustc --edition=2021 examples/rust/07-arithmetic.rs -o /tmp/rabaey-arithmetic
/tmp/rabaey-arithmetic
sh examples/check.sh
```

These are synthetic first-order examples. Dynamic circuit behavior, metastability, modern process rules, and package effects require more detailed simulation and measurements. Delay values in the RC example use normalized units; the high-performance chapter uses SI units, and the register model does not infer analog setup or hold behavior. The arithmetic code exhaustively checks carry-save identity over a bounded four-bit model.
