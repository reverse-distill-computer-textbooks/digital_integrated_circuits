# 4. Designing Combinational Logic Gates in CMOS

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Complementary static gates

Build a conducting pull-down network for output zero; the dual pull-up network conducts on the opposite input set. A two-input NAND uses series NMOS and parallel PMOS. Stacking changes effective drive, so do not compare NAND and NOR by transistor count alone.

## Ratioed logic

An always-on weak load plus logic network reduces transistor count, but low-level voltage and static contention depend on transistor-strength ratios. Prefer complementary static logic when wide margin and idle power matter.

## Pass devices and transmission gates

A single NMOS passes a strong low and may lose high-level headroom; a PMOS complements it. Two oppositely controlled devices can pass both levels, but a pass network is not automatically a restoring buffer.

## Precharge and evaluation

Dynamic logic initializes a node before evaluation. The node can only move in its evaluation direction and may suffer leakage or charge sharing. Domino adds restoration but constrains the monotonic behavior of cascaded data.

## Choice and layout

Choose structures for actual transition arcs, fan-in, load, and routability. Ordering transistors to share diffusion can reduce area and parasitics, but topology and rule legality still come first.

## Check yourself

If a dynamic output is discharged during evaluate, can a later input change make it high before precharge? Not in the ideal ordinary precharge/evaluate scheme.

## Paired lab

Evaluate static CMOS pull-up/pull-down duals. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/04-combinational.py)
- [Rust](../examples/rust/04-combinational.rs)
