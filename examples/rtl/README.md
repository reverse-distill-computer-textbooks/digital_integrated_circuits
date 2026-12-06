# Carry-save compression in SystemVerilog

The compressor keeps the parity bit in its current column and moves the majority bit into the next more significant column. There is no carry chain in the compressor itself. The testbench combines the two vectors only to check value preservation; a real multiplier may send them through another compressor first.

From the repository root:

```sh
iverilog -g2012 -s carry_save_tb -o /tmp/csa \
    examples/rtl/carry_save.sv examples/rtl/carry_save_tb.sv
vvp /tmp/csa
```

The test exhausts all 4,096 triples of four-bit unsigned operands. The final mathematical sum needs six bits. This is logical RTL simulation, not a comparison of mapped gate depth, routed timing, area, or energy.
