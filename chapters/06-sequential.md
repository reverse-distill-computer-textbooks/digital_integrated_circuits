# 6. Designing Sequential Logic Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## State and sampling

A combinational result depends on current inputs; a storage element retains history. Define the interval during which a latch is transparent separately from any edge-triggered register behavior.

## Static storage

Cross-coupled inversion provides restoring feedback. A latch can combine gated input and hold feedback; cascading opposite phases supports edge-triggered behavior. Check reset, scan, and enable interactions as well as the D input.

## Dynamic storage

A sampled charge can encode state temporarily with low area. Leakage limits stop-clock and low-frequency operation; charge sharing, coupling, and races need careful evaluation.

## Pipelines and edge conventions

Pipelining raises throughput when indivisible path stages fit more tightly, while adding register latency, area, and clock power. Latches permit borrowing if phase timing and race checks permit it.

## Alternative sequencing

Pulse-controlled designs, special registers, and different clock arrangements can lower overhead but impose minimum-pulse and hold requirements. Use only when verification and clocking infrastructure can support the assumptions.

## Check yourself

Does increasing clock period always fix bad data capture? No. A hold violation may happen directly after the same active edge.

## Paired lab

Trace a master–slave register through both clock levels. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/06-sequential.py)
- [Rust](../examples/rust/06-sequential.rs)
