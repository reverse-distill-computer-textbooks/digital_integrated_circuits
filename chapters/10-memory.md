# 10. Designing Memory and Array Structures

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Array organization

Large memory is usually tiled into banks, rows, and columns to limit wire capacitance and match aspect ratio. Distinguish capacity, ports, latency, throughput, and refresh/control overhead.

## Read-only storage

Decode addresses into selected words, with values determined by fabrication or a programming mechanism. Use ROM when a stable table is large or naturally regular; combinational logic can beat a tiny repetitive table.

## SRAM cell and periphery

A cross-coupled cell stores state with supply applied. Access transistors connect it to bitlines; read disturb and write success impose different strength ratios. Precharge and sense amplifiers reduce the swing needed before reading.

## DRAM and refresh

Charge stored on a small capacitor shares with a much larger bitline. Sense and restore after reading and refresh before leakage destroys the bit distinction. Dense arrays trade cell area for stricter periphery and scheduling.

## Other regular arrays

FIFO and shift registers expose order instead of random addressing. CAM tests stored rows against a key, prioritizing matches as needed; regular logic arrays can share product terms rather than duplicate them.

## Margins and manufacturing

Cell mismatch, half-selected exposure, supply noise, and sense offsets alter array behavior. Redundancy and ECC handle specific defect/error classes but cannot repair arbitrary correlated failure.

## Check yourself

Why is a tiny bitline difference important during a DRAM read? It is the evidence a sense amplifier amplifies and then uses to restore the storage node.

## Paired lab

Measure bitline charge sharing and enforce a read threshold. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/10-memory.py)
- [Rust](../examples/rust/10-memory.rs)
