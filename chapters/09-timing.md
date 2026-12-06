# 9. Timing Issues in Digital Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Clocking and timing budgets

Use bounded max/min launch-to-capture times. Define skew as capture arrival minus launch arrival: positive skew helps setup for a single full-cycle path but makes hold more stringent, all else equal.

## Clock distribution

Balance clock branches to meet skew and slew, and budget source jitter separately. Clock trees and grids trade locality, power, and control; an apparently balanced schematic does not include extracted coupling and package supply behavior.

## Asynchronous handshakes

Request/acknowledge protocols can sequence work without a global clock edge, but need explicit completion and valid-data assumptions. A bundled-data handshake requires data to settle before the receiver treats a request as valid.

## Crossing and arbitration

A single-bit synchronizer lowers metastability risk exponentially with extra resolution time under an appropriate model; it does not guarantee correctness for arbitrary pulses or independent synchronization of a bus. Handshakes and asynchronous FIFOs solve different crossing cases.

## Clock generation

Phase-locked loops can multiply clock frequencies through feedback; phase alignment by a delay mechanism is a distinct design objective. Budget startup/lock, jitter transfer, and transition modes rather than assuming a generated clock is always valid.

## Check yourself

Can a positive capture skew increase allowed max delay and create a new minimum-delay violation at the same time? Yes; evaluate both inequalities.

## Paired lab

Compute signed-skew setup and hold margins. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/09-timing.py)
- [Rust](../examples/rust/09-timing.rs)
