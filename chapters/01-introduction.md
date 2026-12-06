# 1. Introduction

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Why integrate?

On-chip connections replace many board traces and component pins, often reducing latency and energy per signal. Fabrication separates design cost from replication cost; whether this is economical still depends on yield, packaging, and volume.

## Abstraction and scope

Treat functionality, circuit structure, and physical geometry as related descriptions with different failure modes. A correct Boolean expression does not tell you whether a long line will deliver a usable edge before setup time.

## Design quality

Compare area, delay, energy, and robustness at a fixed workload. Propagation delay and rise time are distinct. Define noise margin from guaranteed source and receiver thresholds, not from a nominal midpoint.

## Design workflow

Write the contract, model the critical paths and their capacitance, estimate energy, then refine against actual device and layout data. Reuse a cell only when its characterized operating conditions cover your application.

## Check yourself

If A consumes 3 nJ in 20 ns and B consumes 2 nJ in 30 ns, which should you pick? A wins latency, B wins energy, and both have the same energy-delay product; other constraints decide.

## Paired lab

Pareto-filter candidate metrics. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/01-introduction.py)
- [Rust](../examples/rust/01-introduction.rs)
