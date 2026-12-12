# 5. Very High Performance Digital Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

> **Historical material.** Most of this chapter (saturating bipolar logic, TTL, ECL as a mainstream logic family, BiCMOS gates, GaAs MESFET logic, cryogenic logic) describes technologies that were serious contenders when the first edition appeared in 1996 and have since retreated to niches. They are taught here at the depth a course using that edition would examine, and each historical item is labelled. The analysis methods (charge-control reasoning, current steering, swing-versus-current trade-offs, delay-versus-load lines) remain useful today.

All numbers in the worked examples are illustrative values chosen for these notes, not data for any particular process. Thermal voltage V_T = kT/q ≈ 25.9 mV at 300 K. Do not confuse V_T (thermal voltage, bipolar sections) with V_Tn/V_Tp (MOS threshold voltages) or V_TE/V_TD (MESFET thresholds).

## Learning goals

After working through this chapter you should be able to:

- Explain, from t_p ≈ C·ΔV/I, the three levers for speed (less capacitance, less swing, more current) and why the exponential bipolar characteristic lets a gate switch fully on a swing of a few hundred millivolts.
- Describe the bipolar transistor's operating regions with the Ebers–Moll/charge-control picture, and derive the saturation storage time that makes saturating logic (RTL/DTL/TTL) slow.
- Analyse an ECL gate: output levels, reference voltage, the role of the emitter followers, noise margins from the differential-pair transfer curve, first-order rising/falling delays and static power; and design ECL/CML logic with wired-OR and series gating.
- Explain how a BiCMOS gate works, why it loses 2·V_BE of swing, and compute the load capacitance above which it beats a CMOS gate.
- Summarise the GaAs MESFET and DCFL logic style (compute V_OL of a DCFL inverter) and the case for and against low-temperature and superconducting logic.

## The speed budget

### What sets the delay of a gate

To first order every gate delay is "move a charge with a current":

```text
t_p ≈ C · ΔV / I          (C = load seen by the gate, ΔV = voltage the node must move
                           to reach the switching point, I = average available current)
```

So there are exactly three levers, and each one has a price:

| Lever | How it is pulled | What it costs |
|---|---|---|
| Smaller C | small devices, low-capacitance substrates (semi-insulating GaAs, SOI), short wires, low fan-out | density limits, process cost; wire C stops scaling |
| Smaller ΔV | reduced-swing logic (ECL, CML, DCFL) | smaller noise margins; need for level conversion; a fixed bias current flows regardless of swing |
| Larger I | wider devices, higher-transconductance devices (bipolar), more supply current | power; the larger device adds its own capacitance (self-loading) |

Beyond this C·ΔV/I picture, gate delay is limited by:

1. **Intrinsic device speed.** A transistor cannot switch faster than carriers cross it. For a bipolar transistor the forward transit time τ_F (base transit plus collector depletion transit) sets the unity-current-gain frequency f_T ≈ g_m / (2π(C_π + C_μ)), with C_π including the diffusion capacitance C_D = τ_F·g_m. For a MOSFET the channel transit time is roughly L²/(μ·V_DS) for a long channel and L/v_sat for a velocity-saturated one.
2. **Parasitic capacitance**: junction capacitances (collector–substrate C_CS, base–collector C_μ, MOS drain junctions), the Miller multiplication of feedback capacitors, and the gate's self-loading.
3. **Stored charge.** A bipolar transistor driven into saturation stores excess minority charge that must be removed before it can turn off; this is the single biggest reason early bipolar logic was slower than its devices.
4. **Interconnect and fan-out.** At high speed, wiring, package pins and off-chip transmission lines dominate; a family's ability to drive a 50 Ω line matters as much as its internal gate delay.

### Transconductance: why bipolar was the speed king

The current a device delivers for a given input swing is its transconductance g_m = ∂I_out/∂V_in.

```text
Bipolar (forward active):  I_C = I_S·exp(V_BE/V_T)       ⇒  g_m = I_C / V_T
MOS, square law (sat.):    I_D = (k'/2)(W/L)(V_GS−V_Tn)²  ⇒  g_m = 2·I_D / (V_GS − V_Tn)
MOS, velocity saturated:   I_D ≈ W·C_ox·v_sat·(V_GS−V_Tn) ⇒  g_m ≈ I_D / (V_GS − V_Tn)
```

At I = 1 mA a bipolar transistor gives g_m = 1 mA / 25.9 mV ≈ 38.7 mS (g_m/I ≈ 38.7 V⁻¹). A square-law MOSFET at an overdrive V_GS − V_Tn = 0.5 V gives g_m/I = 2/0.5 = 4 V⁻¹, so only 4 mS at the same current: roughly ten times less current per volt of input.

The exponential law has a striking consequence for a **differential pair** (two emitter-coupled transistors sharing a tail current I_EE). With α ≈ 1:

```text
I_C1 = I_EE / (1 + exp(−ΔV_in/V_T)),   I_C2 = I_EE − I_C1,   ΔV_in = V_B1 − V_B2
```

The current moves from 10 % to 90 % in one branch while ΔV_in changes by 2·V_T·ln 9 ≈ 4.39·V_T ≈ 114 mV. A full current switch therefore needs only about ±0.1 V of input, and the logic swing can be a few hundred millivolts. Since t_p ∝ ΔV/I, small swing plus high current per volt is the recipe for ECL's speed.

**Example (swing versus current).** A 100 fF node driven by an ECL-style current switch of 1 mA with a 0.4 V swing moves its full swing in C·ΔV/I = 100 fF × 0.4 V / 1 mA = 40 ps. A CMOS gate that must move the same node by V_DD/2 = 1.25 V with an average current of 0.5 mA needs 100 fF × 1.25 V / 0.5 mA = 250 ps. The ECL gate draws its 1 mA permanently, the CMOS gate only during transitions: that is the trade.

### Power–delay product as the figure of merit

Comparisons between logic families historically used the power–delay product PDP = P·t_p (energy per switching event at the measured frequency) and, later, the energy–delay product EDP = PDP·t_p. A static-current family (ECL, CML, DCFL, pseudo-NMOS) burns P = V_supply·I_bias even when idle, so its PDP is fixed by the bias; a CMOS gate's power P = α·C_L·V_DD²·f grows with frequency. Always state the load, the frequency and the activity when quoting a PDP.

## Bipolar approaches

### Bipolar transistor review (Ebers–Moll and charge control)

The **Ebers–Moll model** of an NPN transistor describes it as two coupled diodes:

```text
I_E = I_ES·(e^{V_BE/V_T} − 1) − α_R·I_CS·(e^{V_BC/V_T} − 1)
I_C = α_F·I_ES·(e^{V_BE/V_T} − 1) − I_CS·(e^{V_BC/V_T} − 1)
reciprocity: α_F·I_ES = α_R·I_CS = I_S ;   β_F = α_F/(1 − α_F),  β_R = α_R/(1 − α_R)
```

| Region | BE junction | BC junction | Behaviour | Use in logic |
|---|---|---|---|---|
| Cutoff | reverse/off | reverse | I_C ≈ 0 | "off" switch |
| Forward active | forward (V_BE ≈ 0.7–0.8 V) | reverse | I_C = I_S·e^{V_BE/V_T}, I_B = I_C/β_F | ECL, CML, emitter followers |
| Saturation | forward | forward | V_CE(sat) ≈ 0.1–0.2 V, I_C < β_F·I_B | RTL/DTL/TTL "on" switch |
| Reverse active | reverse | forward | small gain β_R | TTL input transistor |

The **charge-control model** relates currents to the minority charge stored in the base. In forward active the base charge is Q_F = τ_F·I_C, which shows up as the diffusion capacitance C_D = dQ_F/dV_BE = τ_F·g_m. In saturation the base is driven harder than the collector current needs (I_B > I_C/β_F), and an **excess charge** Q_S builds up, decaying with the saturation time constant τ_S:

```text
dQ_S/dt = I_B − I_C,sat/β_F − Q_S/τ_S    (steady state:  Q_S = τ_S·(I_B − I_C,sat/β_F))
```

### Saturating versus non-saturating logic

**Saturating logic** (resistor–transistor logic, diode–transistor logic, TTL) uses the transistor as a switch that is either cut off or saturated. The low output level is a clean V_CE(sat), and the circuits are simple, but turning a saturated transistor off happens in two steps: first the excess charge must be removed (the **storage time** t_s, during which the collector current does not change at all), and only then does the collector voltage start to rise.

**Derivation of the storage time.** Let the transistor be driven with forward base current I_B1 long enough to reach steady state, so the base charge, measured in the same units as the charge-control equation, is τ_S·I_B1. At t = 0 the drive is reversed to an extraction current −I_B2. With the single time constant τ_S the charge relaxes toward −I_B2·τ_S:

```text
Q(t) = −I_B2·τ_S + (I_B1 + I_B2)·τ_S·e^{−t/τ_S}
The device leaves saturation when Q(t) = τ_S·I_C,sat/β_F :
   t_s = τ_S · ln[ (I_B1 + I_B2) / (I_C,sat/β_F + I_B2) ]
```

The formula shows the three remedies: keep I_B1 small (less overdrive), pull charge out hard (large I_B2), or keep the transistor from saturating at all.

**Worked example 1 (storage time).** τ_S = 10 ns, I_B1 = 1 mA, extraction current I_B2 = 0.5 mA, I_C,sat/β_F = 0.2 mA.

```text
t_s = 10 ns · ln[(1 + 0.5)/(0.2 + 0.5)] = 10 ns · ln(2.143) = 10 ns × 0.762 = 7.6 ns
```

Check: with no extraction current (I_B2 = 0) the delay would be 10 ns · ln(1/0.2) = 16.1 ns, so active extraction roughly halves it. Either value is far larger than the few-hundred-picosecond transit time of the same device, which is why the industry moved to non-saturating circuits.

**Ways to avoid saturation:**

- **Schottky clamp.** A metal–semiconductor diode between base and collector conducts at about 0.3–0.4 V, before the BC junction (≈ 0.5–0.6 V for significant conduction). Excess base current is diverted through the diode, V_CE stays at roughly 0.3–0.4 V, and almost no excess charge is stored. Schottky TTL families used this.
- **Current steering.** Do not use the transistor as a switch at all: keep it in forward active and steer a fixed current between two branches. This is the ECL/CML principle.

### TTL, briefly (historical)

The standard TTL NAND gate (5 V supply) has these parts:

1. **Multi-emitter input transistor Q1**, base tied to V_CC through a resistor. If any input is low, Q1's base current flows out of that emitter and Q1 saturates, holding Q2's base near ground. If all inputs are high, Q1 runs in reverse-active mode and its base–collector junction forward-biases into Q2's base.
2. **Phase splitter Q2**, which drives the two output transistors in opposite directions.
3. **Totem-pole output**: Q3 (pull-up, emitter follower with a level-shift diode) and Q4 (pull-down, saturating).

Behaviour: any input low → Q2 and Q4 off, Q3 sources current, output ≈ V_CC − V_BE − V_D ≈ 3.4–3.6 V at light load. All inputs high → Q2 and Q4 saturate, output ≈ V_CE(sat) ≈ 0.1–0.2 V.

A useful detail: when an input falls, Q1 briefly operates in forward-active mode, so its collector current (β times its base current) actively pulls stored charge out of Q2's base, a built-in extraction current I_B2 in the sense of the storage-time formula. The totem pole gives low output impedance in both directions, but during switching Q3 and Q4 conduct briefly together, producing current spikes on the supply.

Standard guaranteed levels: V_OH ≥ 2.4 V, V_OL ≤ 0.4 V, V_IH = 2.0 V, V_IL = 0.8 V, hence NM_H = NM_L = 0.4 V. Approximate datasheet-level figures for the classic 7400-series gate families:

| Family | t_p (approx.) | Power/gate (approx.) | PDP |
|---|---|---|---|
| Standard TTL | 10 ns | 10 mW | 100 pJ |
| Schottky (S) | 3 ns | 19 mW | 57 pJ |
| Low-power Schottky (LS) | 9.5 ns | 2 mW | 19 pJ |

The Schottky clamp traded power for speed, or (in LS) used the removal of storage time to keep speed while cutting current. TTL's voltage levels outlived the family as the "TTL-compatible" interface standard.

### The ECL gate

Emitter-coupled logic is a differential current switch followed by emitter-follower output buffers. A conventional OR/NOR gate, described as a netlist:

```text
Supplies: V_CC = 0 V (ground), V_EE = −5.2 V (classic value)
QA, QB : input transistors; bases = inputs A, B; collectors = node n1; emitters = node e
QR     : reference transistor; base = V_R;      collector = node n2; emitter  = node e
R_C    : one resistor from n1 to V_CC, one from n2 to V_CC
I_EE   : tail current source (or resistor R_E) from node e to V_EE
QF1    : emitter follower, base = n1, collector = V_CC, emitter = output NOR
QF2    : emitter follower, base = n2, collector = V_CC, emitter = output OR
Pull-downs: each output to V_EE through an on-chip resistor/current source,
            or to V_TT = −2 V through a 50 Ω line termination
```

**Operation.** If any input is above V_R by more than about 4·V_T, the tail current flows through n1's resistor; n1 drops by I_EE·R_C and n2 stays at ground. If all inputs are below V_R, the current flows through QR, n2 drops and n1 stays high. Node n1 is therefore NOR(A, B) and n2 is OR(A, B): every ECL gate gives both polarities for free. No transistor ever saturates, so there is no storage time.

**Levels.** Neglecting base current through R_C (small for β ≈ 100):

```text
V_OH = 0 − V_BE(follower)               = −V_BE
V_OL = −I_EE·R_C − V_BE                 (swing ΔV = I_EE·R_C)
V_R  = (V_OH + V_OL)/2                  (reference at mid-swing for symmetric margins)
```

**Why the emitter followers are there.** They are not decoration; each solves a real problem.

1. **Level shift to prevent saturation.** Without them, a high input would be at 0 V on the base while the input transistor's collector sits at −ΔV, forward-biasing the base–collector junction by ΔV. The follower lowers every output by one V_BE, so a high input sits at −V_BE and the emitter node at −2·V_BE. The collector at −ΔV then has V_BC = ΔV − V_BE, which stays below the saturation onset if ΔV is kept below about V_BE.
2. **Low output impedance.** The follower output resistance is about r_e + R_C/(β+1), where r_e = V_T/I_E. This is tens of ohms, enough to drive large on-chip loads and terminated 50 Ω transmission lines off chip.
3. **Isolation.** Load capacitance hangs on the follower's emitter instead of directly on the collector node, so the fast internal current switch sees only a small capacitance.
4. **Wired-OR.** Follower emitters can be tied together; the highest base voltage wins, giving an OR function at no cost (see the logic-design section).

The price is extra power (the follower bias currents) and an asymmetric delay: a follower can source current freely but cannot sink it, so a **falling** output depends on the pull-down resistor or current source.

**Supply choice.** The outputs are referenced to V_CC, which is made the ground rail. The ground is the cleanest supply in a system, and noise on V_EE mainly modulates the tail current and so barely moves the output levels. The total supply current is also nearly constant while gates switch (current is steered, not switched on and off), so ECL produces little supply di/dt noise, a valuable property in mixed analog/digital systems. The reference V_R is produced by a bias network that tracks temperature so that V_R stays centred between V_OH and V_OL as V_BE drifts (about −2 mV/K).

Classic commercial ECL (the MECL 10K-style family) used V_EE = −5.2 V, levels near −0.9 V and −1.75 V, a reference near −1.3 V, and 50 Ω termination to −2 V. These are historical interface values; the example below uses its own round numbers.

### Worked example 2: designing and analysing an ECL gate

**Given:** V_EE = −5.2 V, V_BE = 0.75 V for any conducting transistor, target swing ΔV = 0.8 V, tail current I_EE = 1 mA, β = 100.

**(a) Resistor and levels.**

```text
R_C  = ΔV / I_EE = 0.8 V / 1 mA = 800 Ω
V_OH = −0.75 V,   V_OL = −0.8 − 0.75 = −1.55 V,   V_R = (−0.75 − 1.55)/2 = −1.15 V
```

**(b) Saturation check, input high.** Input at V_OH = −0.75 V puts the emitter node at −0.75 − 0.75 = −1.5 V. The input transistor's collector is at −0.8 V (it carries I_EE). V_CE = −0.8 − (−1.5) = 0.7 V and V_BC = −0.75 − (−0.8) = +0.05 V. A 50 mV forward bias on the BC junction injects negligible charge, so the transistor is still effectively in forward active. Had we chosen ΔV = 1.2 V, V_BC would be 0.45 V and the gate would start to saturate: the swing of a conventional ECL gate is capped at roughly one V_BE.

**(c) Noise margins.** With fraction x = I_C1/I_EE of the current in the input side, the NOR output is V_out = −V_BE − x·ΔV, and x = 1/(1 + e^{−(V_in − V_R)/V_T}). Differentiating:

```text
dV_out/dV_in = −(ΔV / V_T) · x(1 − x)        maximum gain = ΔV/(4V_T) = 0.8/0.1034 = 7.74
Unity-gain points:  x(1 − x) = V_T/ΔV = 0.0323
   ⇒ x = [1 − √(1 − 4V_T/ΔV)]/2 = 0.0334
   ⇒ V_in − V_R = ±V_T·ln[(1 − x)/x] = ±25.9 mV × 3.36 = ±87 mV
V_IL = −1.15 − 0.087 = −1.237 V        V_IH = −1.15 + 0.087 = −1.063 V
NM_L = V_IL − V_OL = −1.237 + 1.55 = 0.313 V
NM_H = V_OH − V_IH = −0.75 + 1.063 = 0.313 V
```

Check: the two margins are equal because V_R is centred, and their sum plus the transition width (2 × 87 mV) equals the swing: 0.313 + 0.313 + 0.174 = 0.80 V. In a real gate the margins are smaller because V_OH, V_OL and V_R each spread with temperature, supply and process; that spread, not the 0.17 V transition region, is why practical swings did not go below a few hundred millivolts.

**(d) First-order delay.** Let the collector node see C_C = 0.1 pF (collector–substrate, base–collector and follower input capacitance) and let the output drive C_L = 0.5 pF. Each follower is biased by an on-chip pull-down current I_EF = 1 mA.

```text
Current switch (collector node through R_C):
   t_coll ≈ 0.69 · R_C · C_C = 0.69 × 800 Ω × 0.1 pF = 55 ps
Output rising (follower sources current; output resistance ≈ r_e + R_C/(β+1)):
   r_e = V_T/I_EF = 25.9 Ω;  R_out = 25.9 + 800/101 = 33.8 Ω
   t_rise ≈ 0.69 × 33.8 Ω × 0.5 pF = 12 ps
Output falling (follower cuts off; only I_EF discharges C_L to the 50 % point, ΔV/2 = 0.4 V):
   t_fall ≈ C_L·(ΔV/2)/I_EF = 0.5 pF × 0.4 V / 1 mA = 200 ps
t_pLH ≈ 55 + 12 = 67 ps,   t_pHL ≈ 55 + 200 = 255 ps,   t_p = (67 + 255)/2 ≈ 161 ps
```

The falling edge dominates, a characteristic ECL asymmetry. Raising I_EF to 2 mA halves t_fall to 100 ps but costs power. A 50 Ω termination to −2 V is far stronger: starting from −0.75 V the output relaxes toward −2 V with time constant 50 Ω × 0.5 pF = 25 ps, reaching the 50 % point (−1.15 V) after 25 ps × ln(1.25/0.85) ≈ 9.6 ps, at the cost of 9–25 mA of static current per output. (This hand model ignores the transistors' own charging times τ_F·I and the Miller effect on C_μ; full ECL delay expressions add terms like those, so treat the numbers as an estimate of where the time goes.)

**(e) Power and PDP.**

```text
P = |V_EE| · (I_EE + 2·I_EF) = 5.2 V × 3 mA = 15.6 mW (independent of frequency)
PDP = 15.6 mW × 161 ps ≈ 2.5 pJ
```

**(f) What halving the swing does.** With ΔV = 0.4 V at the same currents (R_C = 400 Ω), t_coll falls to 28 ps and t_fall to 100 ps, while power stays 15.6 mW: delay scales with swing, power does not. This is the central ECL trade, bounded below by noise margin.

**Comparison with CMOS power.** A CMOS gate switching 0.5 pF at 5 V every cycle uses C·V²·f = 12.5 pJ × f. That equals the ECL gate's 15.6 mW only at f ≈ 1.25 GHz. Below that, CMOS uses less power; this, plus density, is why CMOS displaced ECL everywhere except the very fastest parts.

### Current-mode logic (CML)

CML is ECL without the emitter followers: outputs are taken directly from the collector nodes.

- **Advantages:** fewer devices and no follower bias currents, so lower power; one less V_BE in the supply budget; still fully differential and non-saturating.
- **Level constraint:** outputs swing between 0 V and −ΔV. A high input (0 V) applied to a base whose collector sits at −ΔV forward-biases the BC junction by ΔV, so CML swings are kept small, typically 0.25–0.4 V, which keeps V_BC below the saturation onset.
- **Drive:** the output impedance is R_C (hundreds of ohms), so CML suits short on-chip connections; followers are added where large loads must be driven.
- **Differential signalling:** CML is usually run with true and complement signals on both inputs, doubling the effective input difference and rejecting common-mode noise. The MOS version of the same idea (MOS current-mode logic) is the basis of modern high-speed serial links and frequency dividers; that is companion material beyond the 1996 scope.

### ECL and CML logic design: wired-OR and series gating

**Basic gates.** Parallel input transistors give OR/NOR in one stage with both outputs. AND/NAND follow from De Morgan using complementary inputs (which ECL always has), or from series gating.

**Wired-OR (emitter dotting).** Connecting several follower emitters to one pull-down creates OR: the follower with the highest base voltage sets the output and the others turn off. Two NOR outputs dotted together give

```text
Y = NOR(A, B) + NOR(C, D) = NOT[(A + B)·(C + D)]
```

at no extra delay or devices. Limits: the low level only appears when all dotted outputs are low; the falling edge still depends on one pull-down, so heavily dotted nodes fall slowly; and dotting removes the complementary output for that function. (CMOS outputs must never be dotted, because a high and a low output fight with a low-resistance path from V_DD to ground.)

**Series gating.** Differential pairs are stacked so that one tail current is steered through several levels, each level computing part of the function. Because the current can only take one path from the tail to a collector resistor, the collector node that ends up carrying the current is a logic function of all the levels' inputs.

- Inputs to the lower level must be level-shifted down by one V_BE (an extra emitter follower or diode), and the lower-level reference is V_R2 = V_R1 − V_BE. Each additional level needs another V_BE of headroom, so with V_EE = −5.2 V about three levels were practical.
- Power advantage: a complex function (AND, XOR, multiplexer, latch, full-adder sum) costs one tail current instead of several gates' worth.

**Example: series-gated AND/NAND.** Lower pair: B (shifted) versus V_R2. Its "B high" collector feeds the common emitters of an upper pair A versus V_R1; its "B low" collector goes directly to node N1. Upper pair: A's collector to node N0, the reference transistor's collector to N1. The current reaches N0 only if B = 1 and A = 1, so N0 is pulled low exactly when A·B = 1: N0 = NAND(A, B) and N1 = AND(A, B).

**Example: series-gated XOR.** The lower pair steers by B into one of two upper pairs, both driven by A. Cross-connect their collectors so that the current lands on node P when A = B and on node Q when A ≠ B. Node P is low when A = B, so P = XOR(A, B) and Q = XNOR(A, B): an XOR in a single current-switch delay.

**Example: series-gated D latch.** Lower pair: clock. When CLK = 1 the current goes to an upper pair driven by D (the latch is transparent and the outputs follow D). When CLK = 0 the current goes to a second upper pair whose inputs are the latch's own outputs, cross-coupled: positive feedback holds the state. Two such latches on opposite clock phases make an ECL master–slave flip-flop. This is the same multiplexer-plus-feedback latch structure seen in CMOS in [Chapter 6](06-sequential.md).

## BiCMOS

**Historical.** BiCMOS (bipolar plus CMOS on one die) was popular from the mid-1980s to the mid-1990s for high-speed memories, gate arrays and microprocessor buffers, mostly at 5 V and 3.3 V supplies.

### Motivation

MOS transistors offer high input impedance, density and zero static current; bipolar transistors offer high current per unit input charge (high g_m and current gain β). A BiCMOS gate lets MOS devices do the logic and the bipolar transistors do the heavy lifting on large loads.

### The conventional BiCMOS inverter

```text
Q1 : NPN pull-up,   collector = V_DD, emitter = OUT, base = node b1
Q2 : NPN pull-down, collector = OUT,  emitter = GND, base = node b2
MP : PMOS, source V_DD, drain b1, gate IN   (turns Q1 on when IN = 0)
MN : NMOS, drain OUT, source b2, gate IN    (turns Q2 on when IN = 1)
Z1 : base discharge for Q1, from b1 to GND (resistor, or NMOS gated by IN)
Z2 : base discharge for Q2, from b2 to GND (resistor, or NMOS gated by OUT)
```

- **IN low:** MP on, MN off. MP charges b1 and Q1 sources roughly β times MP's current into the load, so the output rises fast. Z2 holds b2 low so Q2 stays off. The output stops rising when Q1's V_BE drops below conduction, so V_OH ≈ V_DD − V_BE.
- **IN high:** MN on, MP off. MN feeds current from the output node into b2; Q2 sinks about β times that from the load. Z1 removes Q1's base charge so Q1 turns off quickly. The output stops falling when there is too little voltage across MN plus Q2's V_BE, so V_OL ≈ V_BE.
- The discharge elements are essential. Without Z1 and Z2 the bipolar bases would stay charged, and the off transistor would turn off slowly, causing a crowbar current from V_DD to ground through Q1 and Q2.

**Swing loss.** The output swings from about V_BE to V_DD − V_BE, losing 2·V_BE ≈ 1.5 V. At 5 V that leaves 3.5 V (70 % of the supply); at 3.3 V only about 1.7 V (about half). Resistive Z1/Z2 eventually pull the output fully rail to rail, but slowly; full-swing variants add MOS devices in parallel with the bipolars or use feedback. Because V_BE does not scale with the supply, BiCMOS lost its appeal as V_DD fell below about 3 V. Further cautions: the pull-down Q2 can saturate if driven hard; NAND/NOR versions put the logic in the MOS networks (series/parallel PMOS feeding b1, NMOS feeding b2), keeping only two bipolars per gate.

### Delay model and the crossover load

Both CMOS and BiCMOS delays are close to linear in the load:

```text
CMOS:    t_p ≈ 0.69·R_eq·C_L                                   (slope S_C = 0.69·R_eq)
BiCMOS:  t_p ≈ t_0 + C_L·(ΔV/2)/I_out ,  I_out ≈ β_eff·I_MOS     (slope S_B = (ΔV/2)/I_out)
```

t_0 is a fixed overhead: the MOS device must charge the bipolar base node, and the bipolar must build up its base charge (τ_F·I) before the output moves. β_eff is the current gain at the large currents involved; it falls at high injection, so the slope does not improve indefinitely. The CMOS gate wins at small loads (no t_0), the BiCMOS gate at large loads (smaller slope). The **crossover load** is where the delays are equal:

```text
C_x = t_0 / (S_C − S_B)
```

### Worked example 3: BiCMOS delay advantage at large loads

**Given (illustrative, 5 V era):** a CMOS inverter with R_eq = 2.5 kΩ; a BiCMOS gate with the same input capacitance whose MOS devices deliver I_MOS = 0.4 mA into the base, β_eff = 25 (I_out = 10 mA), output moving ΔV/2 = 1.75 V to reach mid-swing (swing 0.75 V to 4.25 V), and overhead t_0 = 150 ps.

```text
S_C = 0.69 × 2.5 kΩ = 1.725 ps/fF
S_B = 1.75 V / 10 mA = 175 Ω  →  0.175 ps/fF
C_x = 150 ps / (1.725 − 0.175) ps/fF = 96.8 fF

C_L = 50 fF :  CMOS 50 × 1.725 = 86 ps    BiCMOS 150 + 9 = 159 ps     (CMOS 1.8× faster)
C_L = 2 pF  :  CMOS 3450 ps               BiCMOS 150 + 350 = 500 ps   (BiCMOS 6.9× faster)
```

Check: at C_x both give 167 ps (CMOS: 96.8 fF × 1.725 ps/fF = 167 ps; BiCMOS: 150 + 96.8 × 0.175 = 167 ps).

**The fair comparison.** A designer would never drive 2 pF from a single minimum inverter; a tapered CMOS buffer chain ([Chapter 8](08-interconnect.md)) is the real competitor. Take a unit inverter with input capacitance 10 fF, equal self-loading 10 fF and R_eq = 2.5 kΩ, so a stage with fan-out f has delay 0.69 × 2.5 kΩ × 10 fF × (1 + f) = 17.25 ps × (1 + f). For an overall fan-out F = 2 pF/10 fF = 200, N stages each of fan-out F^(1/N) give: N = 3 → 354 ps, N = 4 → 328 ps (optimum, f ≈ 3.8), N = 5 → 335 ps. With these numbers the optimally tapered CMOS chain beats the single BiCMOS gate. BiCMOS's real advantage was drive per unit input capacitance, which lets a buffer use fewer, smaller stages and so less area and input load; quoted speed-ups over well-tapered CMOS were therefore much smaller than single-gate comparisons suggest, and they shrank as supplies fell. Exams commonly ask for the single-gate crossover; be ready to state this caveat.

### BiCMOS drivers and where BiCMOS was used

Typical historical uses: output and bus drivers, clock drivers, memory word-line drivers and sense amplifiers (a bipolar differential pair is an excellent fast sense amplifier), and ECL-compatible I/O on CMOS chips. The bipolar transistors also made fast ECL-style circuits possible on the same die, for example in high-speed SRAMs.

## Non-silicon historical options

### GaAs MESFET logic (historical)

**Why GaAs?** Electrons in lightly doped GaAs have a low-field mobility of roughly 8500 cm²/V·s versus about 1400 cm²/V·s in silicon, and show velocity overshoot at short channel lengths. Semi-insulating GaAs substrates (resistivity around 10⁷–10⁸ Ω·cm) give very small parasitic wiring and junction capacitance. The wider bandgap (1.42 eV versus 1.12 eV) helps at high temperature and under radiation. **Against:** hole mobility is poor (around 400 cm²/V·s), so there is no good complementary logic; there is no stable native oxide, so the transistor is a **MESFET** with a Schottky-barrier gate; wafers were smaller, more fragile, more defective and more expensive, limiting integration to tens of thousands of gates when CMOS reached millions; and at high fields the saturated-velocity advantage over silicon is modest.

**The MESFET.** A Schottky metal gate depletes an n-type channel. Its threshold V_T (pinch-off) is set by the channel doping and thickness:

- Depletion mode (D-MESFET): V_TD < 0, typically −0.5 to −1 V; conducts with V_GS = 0.
- Enhancement mode (E-MESFET): V_TE > 0, typically +0.1 to +0.25 V.

A simple model uses the square law with saturation current I_D = β(V_GS − V_T)²(1 + λV_DS) (note: no factor ½, β absorbs it) and in the linear region I_D = β[2(V_GS − V_T)V_DS − V_DS²]; more accurate models multiply by tanh(αV_DS) to fit the early saturation. **Key constraint:** the gate is a Schottky diode, which conducts noticeably once V_GS exceeds about 0.6–0.7 V. Gate voltages, and hence logic swings, are clamped below that value, and a high input draws gate current.

**Logic families.**

- **BFL (buffered FET logic):** D-MESFETs only; the gate is followed by a source follower and level-shifting diodes so that its output can turn the next D-MESFET off with a negative voltage. Two supplies, large swing, good margins, high power.
- **SDFL (Schottky diode FET logic):** the logic OR is done by small Schottky diodes at the input, followed by a D-MESFET inverter and level shifting. Denser and lower power than BFL.
- **DCFL (direct-coupled FET logic):** the GaAs counterpart of NMOS logic with a depletion load. E-MESFET drivers, a D-MESFET load with gate tied to source (a current source), a single small supply (around 1–2 V). It became the dominant GaAs VLSI style because it is compact and low power. NOR gates (parallel drivers) work well; series drivers (NAND) are poor because V_OL rises and margins are already small.

**DCFL operation.** With the output high, the load current flows into the gate diode of the next stage, which clamps V_OH ≈ 0.7 V. With the input high, the driver is in its linear region and V_OL is set by the driver-to-load strength ratio, exactly like a ratioed pseudo-NMOS gate ([Chapter 4](04-combinational.md)). Static current flows in both states, and the swing (≈ 0.6 V) and noise margins (≈ 0.1–0.2 V) are small.

### Worked example 4: V_OL of a DCFL inverter

**Given:** V_DD = 2 V; load D-MESFET V_TD = −0.6 V, β_L; driver E-MESFET V_TE = 0.2 V, β_D = 4·β_L; input high = V_OH = 0.7 V (clamped by the gate diode).

```text
Load (V_GS = 0, saturated):  I_L = β_L·(0 − V_TD)² = 0.36·β_L
Driver (linear):             I_D = β_D·[2(0.7 − 0.2)·V_OL − V_OL²] = 4β_L·(V_OL − V_OL²)
Set I_D = I_L:               4(V_OL − V_OL²) = 0.36  ⇒  V_OL² − V_OL + 0.09 = 0
V_OL = [1 − √(1 − 0.36)]/2 = (1 − 0.8)/2 = 0.10 V
```

Checks: the driver is linear (V_DS = 0.10 V < V_GS − V_TE = 0.5 V); the load is saturated (V_DS = 1.9 V > 0 − V_TD = 0.6 V). The low noise margin is roughly V_TE − V_OL = 0.1 V: tiny, which is why DCFL demanded tight threshold control. With β_D = 10·β_L, V_OL falls to 0.037 V (margin ≈ 0.16 V) at the price of a larger driver. With β_L = 0.1 mA/V², I_L = 36 µA, so the gate dissipates 2 V × 36 µA = 72 µW while its output is low (and a similar current flows into the next gate's diode while high).

### Low-temperature operation (historical/companion)

Cooling CMOS to liquid-nitrogen temperature (77 K) was studied seriously in the late 1980s and early 1990s:

- Carrier mobility rises (reduced phonon scattering), typically by a factor of about 2–4 in the channel, and saturation velocity rises somewhat, so drive current increases.
- The subthreshold swing scales with T: the ideal S = (kT/q)·ln 10 drops from 59.5 mV/decade at 300 K to about 15 mV/decade at 77 K. Thresholds can therefore be lowered without leakage problems, and junction leakage almost vanishes, so dynamic nodes hold charge far longer.
- Metal wire resistivity drops by several times, reducing interconnect RC.
- Thresholds shift upward and must be re-targeted; hot-carrier degradation becomes worse; bipolar transistors lose current gain at low temperature, so cooled BiCMOS/ECL is unattractive.
- The cryostat, its power and its packaging cost limited this to a few high-end systems.

### Superconducting logic (historical)

Josephson-junction logic switches in picoseconds at microwatt power levels per gate but needs liquid-helium temperature (about 4 K). Major industrial programmes of the 1970s and 1980s ended without mainstream products, because early latching circuits required AC power, gates were hard to reset, and integration and cryogenic packaging were difficult. Later single-flux-quantum (RSFQ) logic, which represents bits as magnetic flux pulses, revived research interest; that is companion material beyond the 1996 mainstream.

## Historical reading

Author-hosted first-edition addenda preserve the older bipolar, BiCMOS, and non-silicon material. A switch to CMOS focus in the later edition was an editorial and technology emphasis shift, not evidence that all other families disappeared.

Where these ideas live on: current-mode (CML/MCML) circuits in multi-gigabit serial transceivers and frequency dividers; SiGe heterojunction bipolar transistors and ECL-style circuits in very high-speed communication ICs; BiCMOS in RF and mixed-signal processes; GaAs (and other III–V devices) in RF power amplifiers and microwave front ends rather than digital logic; cryogenic CMOS and superconducting logic in research on quantum-computer control. The reasoning of the chapter (delay = C·ΔV/I, swing versus noise margin, static versus dynamic power, fixed overhead versus slope against load) transfers directly to modern low-swing interconnect and clock design.

## Common mistakes / exam traps

- **Confusing the two V_T's.** In bipolar formulas V_T = kT/q ≈ 26 mV; in MOS formulas V_T is a threshold voltage of hundreds of millivolts. State which you mean.
- **Thinking that a smaller swing reduces ECL power.** P = |V_EE|·(I_EE + follower currents) does not depend on swing; smaller swing buys speed, not power.
- **Forgetting the emitter-follower asymmetry.** A follower actively drives rising edges only. The falling edge is set by the pull-down current/resistor, so t_pHL ≫ t_pLH unless the pull-down is strong.
- **Treating the emitter followers as optional in ECL.** Without the V_BE level shift, a high input saturates the input transistor once the swing exceeds a few hundred millivolts; that is exactly why CML keeps its swing small.
- **Wrong sign conventions.** In ECL the highest voltage is ground; "high" is about −0.75 to −0.9 V and "low" more negative. Do not write positive levels for a negative-supply ECL gate.
- **Forgetting level shifting in series gating.** Each lower level needs inputs and references shifted down by one V_BE, and every level eats a V_BE of supply headroom.
- **Mixing up storage-time terms.** In t_s = τ_S·ln[(I_B1 + I_B2)/(I_C,sat/β + I_B2)], I_B2 is the magnitude of the reverse (extraction) current; overdrive (large I_B1) increases t_s.
- **Quoting BiCMOS swing as rail to rail.** Conventional BiCMOS swings from V_BE to V_DD − V_BE; the 2·V_BE loss is the killer at low supply.
- **Claiming BiCMOS is always faster.** Below the crossover load (tens to ~100 fF) CMOS is faster because of t_0; and against a tapered CMOS buffer the advantage shrinks.
- **Treating GaAs as a straightforward faster CMOS.** No good p-type device, Schottky-clamped gate voltage, ratioed DCFL with static power and small margins, and low integration density.
- **Comparing families by PDP without stating frequency.** A static-current family's power is constant while CMOS power scales with α·f.

## Summary / cheat sheet

```text
Delay basics       t_p ≈ C·ΔV/I ; levers: C ↓, ΔV ↓, I ↑ (each has a cost)
Transconductance   bipolar g_m = I_C/V_T (38.7 mS at 1 mA) ; MOS g_m = 2I_D/(V_GS−V_Tn)
Diff pair          I_C1 = I_EE/(1+e^{−ΔV_in/V_T}) ; 10–90 % over 4.39·V_T ≈ 114 mV
Storage time       t_s = τ_S·ln[(I_B1+I_B2)/(I_C,sat/β_F + I_B2)] ; avoid by Schottky clamp
                   or current steering
TTL                multi-emitter input, phase splitter, totem pole; V_OH≥2.4, V_OL≤0.4,
                   V_IH=2.0, V_IL=0.8 → NM = 0.4 V
ECL levels         V_OH = −V_BE ; V_OL = −V_BE − I_EE·R_C ; V_R = (V_OH+V_OL)/2
ECL margins        max gain ΔV/(4V_T); unity gain at x(1−x)=V_T/ΔV ;
                   V_IL,IH = V_R ∓ V_T·ln[(1−x)/x]
ECL delay          t_coll ≈ 0.69·R_C·C_C ; rise ≈ 0.69(r_e + R_C/(β+1))C_L ;
                   fall ≈ C_L(ΔV/2)/I_EF (or RC to V_TT)
ECL power          P = |V_EE|(I_EE + ΣI_EF), independent of f and swing
Followers          level shift (no saturation), low Z_out, isolation, wired-OR
CML                no followers, swing ≈ 0.25–0.4 V, lower power, weaker drive
Series gating      stacked pairs, one tail current, shift by V_BE per level (AND, XOR, MUX, latch)
BiCMOS             V_OH ≈ V_DD−V_BE, V_OL ≈ V_BE ; t_p = t_0 + S_B·C_L ; C_x = t_0/(S_C − S_B)
DCFL               E-driver + D-load; V_OH clamped ≈ 0.7 V; V_OL from ratio (like pseudo-NMOS)
Low T (77 K)       μ ↑ 2–4×, S = (kT/q)ln10 → ≈15 mV/dec, leakage ↓, wire R ↓, cryo cost
```

## Check yourself

At a fixed current, does halving the load swing halve the first-order charge-transfer time? Yes in t≈CΔV/I at fixed C, not necessarily in a full interface path.

## Practice problems

**Problem 1 (transconductance).** Compare the transconductance of a bipolar transistor at I_C = 0.5 mA with that of a square-law MOSFET at I_D = 0.5 mA and overdrive 0.3 V. By what factor does the bipolar device win?

**Solution.** Bipolar: g_m = I_C/V_T = 0.5 mA / 25.85 mV = 19.3 mS. MOS: g_m = 2I_D/(V_GS − V_Tn) = 2 × 0.5 mA / 0.3 V = 3.33 mS. Ratio 19.3/3.33 ≈ 5.8. The bipolar device delivers almost six times more current change per volt of input at the same bias current; equivalently, it needs a much smaller input swing to steer the same current.

**Problem 2 (ECL design).** Design a conventional ECL gate with V_BE = 0.8 V, swing 0.6 V, I_EE = 0.75 mA. Find R_C, V_OH, V_OL, V_R; check that the input transistor does not saturate when its input is high; and compute the ideal noise margins from the differential-pair curve.

**Solution.** R_C = 0.6 V / 0.75 mA = 800 Ω. V_OH = −0.8 V, V_OL = −0.8 − 0.6 = −1.4 V, V_R = −1.1 V. Input high: emitter node at −0.8 − 0.8 = −1.6 V, collector at −0.6 V, so V_BC = −0.8 − (−0.6) = −0.2 V (reverse biased): safely non-saturated. Margins: V_T/ΔV = 0.02585/0.6 = 0.0431, x = [1 − √(1 − 0.1723)]/2 = 0.0451, V_T·ln[(1 − x)/x] = 25.85 mV × ln(21.16) = 78.9 mV. V_IH = −1.1 + 0.079 = −1.021 V, V_IL = −1.179 V, NM_H = −0.8 − (−1.021) = 0.221 V, NM_L = −1.179 − (−1.4) = 0.221 V. Check: 0.221 + 0.221 + 0.158 = 0.600 V = swing.

**Problem 3 (storage time).** A saturating switch has τ_S = 8 ns, I_B1 = 0.6 mA and I_C,sat/β_F = 0.15 mA. Compute the storage time for extraction currents I_B2 = 0, 0.3 mA and 0.6 mA. What would a Schottky clamp change?

**Solution.** t_s = 8 ns × ln[(0.6 + I_B2)/(0.15 + I_B2)]. I_B2 = 0: 8 × ln 4 = 11.1 ns. I_B2 = 0.3 mA: 8 × ln(0.9/0.45) = 8 × ln 2 = 5.5 ns. I_B2 = 0.6 mA: 8 × ln(1.2/0.75) = 8 × 0.470 = 3.8 ns. Stronger extraction helps, but only logarithmically. A Schottky clamp diverts the excess base current around the BC junction so almost no excess charge is stored; t_s then essentially vanishes and only the normal active-region switching time remains.

**Problem 4 (ECL scaling).** Using the gate of worked example 2 (R_C = 800 Ω, I_EE = 1 mA, C_C = 0.1 pF, C_L = 0.5 pF, I_EF = 1 mA, |V_EE| = 5.2 V), find t_coll, the follower fall time and the power for: (a) R_C halved; (b) I_EE halved with R_C doubled (same swing); (c) I_EF doubled.

**Solution.** Baseline: 55.2 ps, 200 ps, 15.6 mW. (a) Swing 0.4 V: t_coll = 0.69 × 400 Ω × 0.1 pF = 27.6 ps; fall = 0.5 pF × 0.2 V / 1 mA = 100 ps; power unchanged at 15.6 mW (but margins roughly halve). (b) Swing still 0.8 V: t_coll = 0.69 × 1600 Ω × 0.1 pF = 110.4 ps; fall unchanged at 200 ps; P = 5.2 V × (0.5 + 2) mA = 13.0 mW: a small power saving for doubling the internal delay. (c) t_coll unchanged; fall = 0.5 pF × 0.4 V / 2 mA = 100 ps; P = 5.2 V × (1 + 4) mA = 26.0 mW. The follower currents dominate the power budget for heavy loads.

**Problem 5 (series gating).** Design a 2:1 multiplexer Y = S·A + S̄·B as a single series-gated ECL current switch. State which inputs are level-shifted and give the path of the current for each input combination.

**Solution.** Lower pair: S (level-shifted by one V_BE) versus V_R2 = V_R1 − V_BE. The S-high collector feeds the emitters of upper pair 1 (A versus V_R1); the S-low collector feeds upper pair 2 (B versus V_R1). Tie the A-side and B-side collectors to node N (through R_C to ground) and both reference-side collectors to node M. The current reaches N when (S = 1 and A = 1) or (S = 0 and B = 1), i.e. N is low exactly when Y = 1. So N = Ȳ and M = Y; take Y from the follower on M. Paths: S=1, A=1 → N; S=1, A=0 → M; S=0, B=1 → N; S=0, B=0 → M. Only S is shifted; A and B drive the top level directly at standard ECL levels. One tail current implements the whole function.

**Problem 6 (wired-OR).** Two ECL NOR gates, one with inputs A, B and one with inputs C, D, have their NOR outputs dotted onto a single pull-down. (a) What function appears? (b) Why can't CMOS outputs be dotted? (c) What happens to the falling edge?

**Solution.** (a) The follower with the higher base sets the output, so Y = (A + B)′ + (C + D)′ = NOT[(A + B)·(C + D)], an OR-AND-INVERT function obtained without an extra gate. (b) A CMOS high output and low output tied together form a low-resistance path V_DD → PMOS → NMOS → ground: large static current and an undefined level. Emitter followers avoid this because the follower with the lower base simply turns off. (c) The output falls only when both followers are low, and then the single pull-down must discharge the combined (larger) capacitance, so the falling delay grows with the number of dotted outputs.

**Problem 7 (BiCMOS crossover).** A CMOS inverter has R_eq = 2 kΩ. A BiCMOS gate with equal input capacitance has t_0 = 120 ps and slope 0.12 ps/fF. Find the crossover load and the speed ratio at 5 pF. Then compare the BiCMOS output swing at a 5 V supply (V_BE = 0.75 V) and a 3.3 V supply (V_BE = 0.8 V).

**Solution.** S_C = 0.69 × 2 kΩ = 1.38 ps/fF. C_x = 120/(1.38 − 0.12) = 95 fF. At 5 pF: CMOS 1.38 × 5000 = 6900 ps; BiCMOS 120 + 0.12 × 5000 = 720 ps; ratio 9.6. Swing: 5 − 2 × 0.75 = 3.5 V (70 % of V_DD); 3.3 − 2 × 0.8 = 1.7 V (about 52 %). The shrinking fraction of usable swing (hence shrinking noise margin and slower switching of the CMOS gates it drives) is why BiCMOS faded at low supplies.

**Problem 8 (DCFL).** Repeat worked example 4 with β_D = 6·β_L. Then with β_L = 0.2 mA/V², find the static current and power while the output is low.

**Solution.** 6(V_OL − V_OL²) = 0.36 ⇒ V_OL² − V_OL + 0.06 = 0 ⇒ V_OL = [1 − √0.76]/2 = (1 − 0.8718)/2 = 0.064 V. Margin ≈ 0.2 − 0.064 = 0.136 V. Checks: driver linear (0.064 V < 0.5 V), load saturated (1.94 V > 0.6 V). I_L = 0.2 mA/V² × 0.36 V² = 72 µA; P = 2 V × 72 µA = 144 µW while low.

**Problem 9 (family choice).** An ECL gate dissipates 10 mW regardless of activity. A CMOS gate driving 0.2 pF at 3.3 V switches with activity factor α = 0.5. Above what clock frequency does the CMOS gate dissipate more?

**Solution.** P_CMOS = α·C·V²·f = 0.5 × 0.2 pF × 10.89 V² × f = 1.089 pJ × f. Setting 1.089 pJ × f = 10 mW gives f ≈ 9.2 GHz. That is far above any realistic clock for such a gate, so on power grounds CMOS wins; ECL was chosen only when its speed or its constant-current, low-noise properties were essential.

## Paired lab

Compare first-order constant-current swing and bias cost. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/05-high-performance.py)
- [Rust](../examples/rust/05-high-performance.rs)
