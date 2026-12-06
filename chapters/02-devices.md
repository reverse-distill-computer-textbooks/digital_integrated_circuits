# 2. The Devices

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Junctions and diodes

A depleted junction behaves as a nonlinear capacitance and rectifier. Forward current rises rapidly with voltage; reverse bias increases depletion width. Stored minority carriers after forward conduction can delay reverse recovery even if static current was described correctly.

## MOS transistor

Under the ideal long-channel model an NMOS with VGS>VT has a conductive channel. The small-VDS region behaves roughly resistively; saturation begins near VDS=VGS−VT. Include body effect, parasitic capacitance, and nonideal current when they directly affect margins.

## Bipolar transistor

A BJT converts a base-emitter voltage change to collector current, with finite base current. Saturating a BJT creates stored charge, which can delay turnoff; this helps explain the historical appeal of nonsaturating ECL.

## Process and models

Separate model parameters (current, capacitance, leakage) from layout rules (width, spacing, enclosure). Resist using a hand model to predict the exact performance of an unfamiliar production process.

## Check yourself

Why can reverse current briefly remain large after a forward-biased junction is switched? Stored minority carriers need time to be removed.

## Paired lab

Compare ideal diode current ratios and junction capacitance. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/02-devices.py)
- [Rust](../examples/rust/02-devices.rs)
