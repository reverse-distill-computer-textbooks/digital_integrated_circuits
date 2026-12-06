# 11. Design Methodologies

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Design styles

Full custom invests engineering effort to extract density, performance, or analog behavior. Standard cells and programmable fabrics trade this control for reuse and shorter development, especially at low volumes.

## Interfaces and hierarchy

Hold module timing, reset, width, ordering, and ownership contracts stable. A naming-only hierarchy does not constrain cross-boundary wire or power loads; budget those explicitly.

## Design automation

A flow maps behavior to netlists and geometry, then extracts results for physical checks. The outputs are conditional on design constraints, library corners, and tool configuration, all of which should be versioned.

## Verification and test

Simulate behavior, compare reference and implementation, check physical rules and timing, and screen fabricated devices. Record the fault and coverage models; observability limitations mean a passing fixture is not proof of correctness.

## Choosing where to spend effort

High-volume, high-energy paths may justify specialized implementation. Use total engineering, mask, die, package, yield, and schedule costs rather than raw cell area when comparing options.

## Check yourself

When does gate-level Boolean equivalence still leave work? Always: it cannot establish routed timing, physical-rule compliance, power integrity, or defect screening by itself.

## Paired lab

Find a design-cost break-even volume. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/11-methodology.py)
- [Rust](../examples/rust/11-methodology.rs)
