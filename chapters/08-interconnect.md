# 8. Coping with Interconnect

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Electrical parameters

Model a wire with resistance from metal geometry and vias, capacitance to neighboring conductors and ground, and sometimes significant inductance. Use a regime appropriate to actual edge rates, not just clock frequency.

## Distributed delay

A uniform RC wire has resistance and capacitance each proportional to length, so intrinsic delay grows roughly as length squared. For branched RC use shared-path resistance weights in the Elmore first moment.

## Coupling and reliability

Opposite transitions can increase effective victim load; a quiet victim can see a bump from an aggressor. Electromigration depends on current density, temperature, and lifetime targets, not timing slack.

## Engineering faster signals

Use spacing, shields, upper metal, and repeaters carefully. Repeaters can cut the wire's quadratic term but add gate parasitics and power, yielding an optimum rather than endless benefit.

## Model selection

Lumped RC suits short structures; distributed ladders improve timing estimates for long resistive routes. Transmission-line behavior needs attention when flight time is comparable to transition time and inductance matters.

## Check yourself

A route is split into two equal RC segments with ideal separate drivers. What happens to their combined intrinsic delay? Approximately half the unsplit value, before real buffer and loading costs.

## Paired lab

Model unbuffered versus repeated uniform RC delay. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/08-interconnect.py)
- [Rust](../examples/rust/08-interconnect.rs)
