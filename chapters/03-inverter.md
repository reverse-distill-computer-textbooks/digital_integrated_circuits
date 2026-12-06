# 3. The Inverter

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Voltage transfer and static margins

An inverter transfer curve is solved from the pull-up/pull-down current balance. For a restoring logic family, use separate high and low thresholds and subtract the relevant output-guarantee/input-limit pair. A larger raw swing does not certify both margins.

## CMOS inverter

A PMOS sources and an NMOS sinks during output transitions. For the simplest one-pole model, half-swing delay is ln(2)·R·C; model rising and falling paths separately, since effective resistances differ.

## Power and sizing

Dynamic charging draws CVDD² per low-to-high event; average also includes leakage and overlap conduction during input transitions. Upsizing one gate reduces its output resistance but increases the previous gate's input load.

## ECL inverter

A differential pair steers approximately constant current across branches; limited voltage swing and avoiding saturation can improve speed. The trade is continuous bias power plus different interface and termination constraints.

## Check yourself

Why can a 20% smaller voltage swing be attractive in a fast family? It may move less charge per transition, though valid noise margins and compatibility have to be checked.

## Paired lab

Measure RC rise/fall threshold times. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/03-inverter.py)
- [Rust](../examples/rust/03-inverter.rs)
