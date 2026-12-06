# 5. Very High Performance Digital Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## The speed budget

Fast gate behavior can come from current steering, small voltage swings, low parasitic charge, and avoiding charge storage. Each has power, noise, conversion, or process costs. Compare delay over realistic loads rather than under testbench-selected conditions.

## Bipolar approaches

ECL steers current without driving the differential pair into saturation; TTL uses different switching and restoration choices, with Schottky clamps historically helping limit saturation. Historical comparisons depend on loading and family-specific variants.

## BiCMOS

MOS input/control networks can be paired with bipolar output drive. Such interfaces may help drive heavy loads, while extra devices, process steps, bias/voltage headroom, and light-load overhead can erase the benefit.

## Non-silicon historical options

GaAs devices and superconducting Josephson logic offered different speed and device/circuit properties from ordinary silicon CMOS. Integration density, fabrication maturity, voltage swing, and system cost (including cryogenics where applicable) are deciding variables.

## Historical reading

Author-hosted first-edition addenda preserve the older bipolar, BiCMOS, and non-silicon material. A switch to CMOS focus in the later edition was an editorial and technology emphasis shift, not evidence that all other families disappeared.

## Check yourself

At a fixed current, does halving the load swing halve the first-order charge-transfer time? Yes in t≈CΔV/I at fixed C, not necessarily in a full interface path.

## Paired lab

Compare first-order constant-current swing and bias cost. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/05-high-performance.py)
- [Rust](../examples/rust/05-high-performance.rs)
