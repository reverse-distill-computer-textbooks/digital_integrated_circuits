# 4. Designing Combinational Logic Gates in CMOS

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After this chapter you should be able to:

- Build any inverting function as a static complementary CMOS gate (PDN plus dual PUN), size it for the same worst-case drive as a reference inverter, and explain why its VTC and delay depend on which inputs switch.
- Compute the Elmore delay of a transistor stack, explain why delay grows roughly quadratically with fan-in, and apply the standard fixes (progressive sizing, input ordering, restructuring, buffering).
- Derive V_OL and the static power of a pseudo-NMOS gate, and explain DCVSL.
- Analyse pass-transistor logic: threshold drop with body effect, its static-power consequence, level restoration, CPL, and transmission gates (resistance, muxes, XOR, chains with buffer insertion).
- Explain dynamic (precharge/evaluate) logic and compute its signal-integrity problems: leakage, charge sharing, coupling, clock feedthrough; explain the cascading problem and its cures (domino, np-CMOS).
- Compute switching activity from signal probabilities, recognise glitching, and choose a logic style; find a common Euler path for a compact layout.

Running example process (companion values, the same as in chapter 3): V_DD = 5 V, V_Tn = −V_Tp = 0.8 V, k'_n = 50 μA/V², k'_p = 20 μA/V², body-effect γ = 0.5 V^½ with 2|φ_F| = 0.6 V, L = 1 μm. The reference inverter is INV-A from chapter 3: (W/L)_n = 2, (W/L)_p = 5, with R_eq ≈ 4.4 kΩ for each device. Sizes below are given as W/L.

## Complementary static gates

### What "static complementary CMOS" means

A **static** gate connects its output, at every moment (apart from switching transients), to V_DD or GND through a low-resistance path. Static complementary CMOS builds each gate from:

- a **pull-down network (PDN)** of NMOS transistors, which conducts exactly when F = 0;
- a **pull-up network (PUN)** of PMOS transistors, which conducts exactly when F = 1.

NMOS devices are used only to pass 0 (they pass a strong 0 but a degraded 1) and PMOS devices only to pass 1. Since an NMOS conducts when its gate is 1 and a PMOS when its gate is 0, a single complementary stage always realises an **inverting** (negative unate) function: F = NOT(something built from AND/OR of the inputs). Non-inverting functions need two stages (for example AND = NAND + inverter).

Properties inherited from the inverter: rail-to-rail swing, ratioless levels, no static power, high input impedance, low output impedance. Cost: 2N transistors for N inputs, and the PMOS devices make the input capacitance large.

### Duality and the construction procedure

Series transistors implement AND (both must conduct); parallel transistors implement OR. The PUN is the **dual** of the PDN: series becomes parallel and vice versa, with each NMOS replaced by a PMOS driven by the same input. Duality guarantees, via De Morgan, that exactly one network conducts for every input combination.

Procedure:

1. Write the function as F = NOT(G) with G an AND/OR expression of uncomplemented inputs (complemented inputs need extra inverters).
2. Build G with NMOS between output and GND: AND → series, OR → parallel. This is the PDN.
3. Take the dual for the PUN between V_DD and output.
4. Size both networks (below), then choose the transistor order inside series stacks (for delay, power and layout).

Basic gates: NAND2 = two NMOS in series, two PMOS in parallel. NOR2 = two NMOS in parallel, two PMOS in series.

### Worked example 4.1: a complex gate F = NOT(D + A·(B + C))

PDN: G = D + A·(B + C). The term B + C is two parallel NMOS (B ∥ C); in series with A; the whole branch in parallel with D.

```text
PDN:  Out ──┬── D ───────────────┬── GND
            └── A ── (B ∥ C) ────┘
PUN (dual):  V_DD ── D ── [ A ∥ (B ── C) ] ── Out
```

Check one row: A = 1, B = 0, C = 1, D = 0. PDN: NMOS A and C are on, so the path A–C conducts and F = 0. PUN: PMOS D is on (D = 0), but PMOS A is off (A = 1) and the branch B–C is broken because PMOS C is off (C = 1), so the PUN does not conduct. Exactly one network conducts. (An exhaustive check over all 16 combinations with Python confirms the duals never conduct together or both stay off.) Transistor count: 4 NMOS + 4 PMOS = 8, versus 14 for a NOR2/AND/OR gate-level realisation.

**Sizing for equivalent drive.** Goal: the worst-case pull-down and pull-up resistances equal those of the reference inverter (NMOS W/L = 2, PMOS W/L = 5). Model each transistor as a resistance ∝ 1/(W/L); series resistances add.

- PDN: the longest conducting path is A in series with B (or C): two devices, so A, B, C get W/L = 2 × 2 = 4. D alone forms a path: W/L = 2.
- PUN: the longest path is D–B–C (three in series): D, B, C get W/L = 3 × 5 = 15. The path D–A must also meet the target: 1/15 + 1/(W/L)_A ≤ 1/5 ⇒ (W/L)_A ≥ 7.5.

So NMOS: D = 2, A = B = C = 4; PMOS: D = B = C = 15, A = 7.5. Notice the large PMOS widths caused by three PMOS in series: in static CMOS, avoid long PMOS stacks (prefer NAND-like structures to NOR-like ones).

### Sizing rules and why NAND beats NOR

| Gate | NMOS W/L | PMOS W/L | Input capacitance per input (∝ W_n + W_p) |
|---|---|---|---|
| Inverter | 2 | 5 | 7 |
| NAND2 | 4 | 5 | 9 |
| NAND3 | 6 | 5 | 11 |
| NOR2 | 2 | 10 | 12 |
| NOR3 | 2 | 15 | 17 |

For the same drive, a NOR2 presents 12/7 = 1.7 times the inverter's input capacitance against 9/7 = 1.3 for NAND2, because its series devices are the slow PMOS. Hence NAND-based logic is preferred in CMOS. Note that sizing for the *worst case* makes the *best case* faster: with both NAND2 PMOS on, pull-up is twice as strong.

### Static properties: the VTC depends on the input pattern

A multi-input gate has several VTCs, depending on which inputs switch. Take the sized NAND2 (NMOS W/L = 4 each, PMOS W/L = 5 each; A is the NMOS next to the output, B the one next to GND).

- **Both inputs switch together.** Two parallel PMOS act like one with W/L = 10 (k_p = 200 μA/V²); two series NMOS act roughly like one with W/L = 2 (k_n = 100 μA/V²). With the chapter-3 formula, r = √2 = 1.414 and V_M = (0.8 + 1.414·4.2)/2.414 = 2.79 V.
- **Only one input switches** (the other held at V_DD). One PMOS (k_p = 100 μA/V²) fights the stack. The crude "series = half width" model gives V_M = 2.5 V, but the held-on transistor is driven by the full V_DD, so the stack is stronger than that model says.

A numerical solution of the series stack (square law, solving for the internal node voltage) gives:

| Switching input(s) | V_M, no body effect | V_M, with body effect |
|---|---|---|
| A and B | 2.79 V | 2.84 V |
| A only (top device) | 2.33 V | 2.37 V |
| B only (bottom device) | 2.21 V | 2.21 V |

Switching only the top input gives a higher V_M than switching only the bottom one, because the top device's source sits above ground (its V_GS is reduced by the internal node voltage, and body effect raises its threshold). A gate's noise margins must be checked for the worst pattern.

### Propagation delay: switch-level RC model and Elmore delay

Model each conducting transistor as a resistor (R_eq, inversely proportional to W/L) and lump the diffusion capacitances at each node. For any RC **tree** driven by a step at its root (node 0, the rail), the **Elmore delay** to node i is

```text
τ_i = Σ over all nodes k of  C_k · R_ik
R_ik = total resistance of the part of the path from the root to i that is shared with the path from the root to k
t_p ≈ 0.69·τ_i
```

For a discharging stack of N transistors with resistances R_1 (next to GND) … R_N (next to the output), internal node capacitances C_1 … C_{N−1} (node j sits above transistor j) and load C_L at the output:

```text
τ = R_1(C_1 + C_2 + … + C_{N−1} + C_L) + R_2(C_2 + … + C_L) + … + R_N·C_L
equal R and C:   τ = R·C·N(N−1)/2 + N·R·C_L
```

The second form shows the fan-in problem: the internal-node term grows **quadratically** with N. Upsizing the stack to keep N·R constant shrinks the C_L term but enlarges the internal and input capacitances. Empirically, t_p ≈ a1·FI + a2·FI² + a3·FO, where FI is the fan-in and FO the fan-out; fan-out adds roughly linearly through C_L (each fan-out gate adds its W_n + W_p of gate capacitance).

### Worked example 4.2: Elmore delay of a NAND4 pull-down

NMOS W/L = 8 each (four times the reference, so each R = 4.4 kΩ/4 = 1.1 kΩ and four in series give the reference 4.4 kΩ). Internal nodes: 6 fF each. C_L = 40 fF. Worst case: the bottom input arrives last, so all internal nodes are still charged.

```text
τ = R·(C_1 + C_2 + C_3 + C_L) + R·(C_2 + C_3 + C_L) + R·(C_3 + C_L) + R·C_L
  = 1.1 kΩ · [(6+6+6+40) + (6+6+40) + (6+40) + 40] fF
  = 1.1 kΩ · 196 fF = 215.6 ps
t_pHL ≈ 0.69 · 215.6 ps = 149 ps
```

Check by simulation: integrating the linear four-section RC ladder numerically gives a 50 % crossing at 154 ps, within 4 % of the Elmore estimate.

How much do the internal nodes cost? Without them τ = 4R·C_L = 176 ps (t_p = 121 ps): the stack's own diffusion adds about 23 %. And growth with fan-in at fixed R = 1.1 kΩ (same C values): τ = 44, 95, 152, 216, 286, 363 ps for N = 1…6, clearly faster than linear.

**Input ordering.** If instead the *top* input (next to the output) arrives last, the lower transistors have already discharged the internal nodes, and only C_L remains to discharge through the whole stack: t_p ≈ 0.69·4R·C_L = 121 ps. Rule: put the **latest-arriving (critical) signal on the transistor closest to the output**.

**Progressive sizing.** In the Elmore sum R_1 multiplies every capacitance, R_N only C_L, so the bottom transistor should be the widest. With the same total resistance 4.4 kΩ split as R_1…R_4 = 0.9, 1.0, 1.2, 1.3 kΩ (bottom to top), τ = 211.4 ps; reversed, 219.8 ps. The effect is modest here because C_L dominates, and in a real layout wider devices also add diffusion capacitance, so progressive sizing matters most when internal capacitances are large.

### Design techniques for large fan-in

1. **Transistor sizing**, remembering that wider devices load the previous stage and self-load (chapter 3).
2. **Progressive sizing**: widest device nearest the rail of the stack.
3. **Input reordering**: critical input nearest the output.
4. **Logic restructuring**: a tree of narrow gates instead of one wide gate (an 8-input AND as two NAND4 plus a NOR2); keep series stacks to about four.
5. **Buffer insertion**: isolate a large fan-out from a high fan-in gate with inverters.

### Logical effort (companion material)

A compact way to size multi-stage paths. A gate's **logical effort** g is its input capacitance divided by that of an inverter with the same drive; from the table above g(NAND2) = 9/7, g(NAND3) = 11/7, g(NOR2) = 12/7, g(NOR3) = 17/7 (with a PMOS/NMOS ratio of 2 the familiar values are 4/3, 5/3, 5/3, 7/3). Stage delay is d = g·h + p (h = C_out/C_in, p = parasitic delay), and a path is fastest when every stage carries the same effort g·h, about 4, generalising the tapered-buffer result of chapter 3.

## Ratioed logic

### Principle

Replace the whole PUN by a single load device that is always on, and keep the PDN. An N-input gate then needs N + 1 transistors instead of 2N. The price: when the PDN conducts, the load and the PDN fight, so V_OL > 0 is set by the **ratio** of their strengths, and static current flows.

Historical loads: resistors, NMOS enhancement or depletion loads (NMOS logic of the 1970s). In a CMOS process the natural choice is **pseudo-NMOS**: a PMOS load with its gate tied to GND.

### Pseudo-NMOS: V_OL derived

V_OH = V_DD (the PDN is off, the PMOS pulls all the way up). For V_OL, the input is V_DD: the NMOS is in its linear region (small V_DS), the PMOS is saturated (V_SD ≈ V_DD > V_DD − abs(V_Tp)). Equate currents (λ = 0):

```text
k_n·[(V_DD − V_Tn)·V_OL − V_OL²/2] = (k_p/2)·(V_DD − |V_Tp|)²
with V_Tn = |V_Tp| = V_T, quadratic in V_OL:
V_OL² − 2(V_DD − V_T)·V_OL + (k_p/k_n)(V_DD − V_T)² = 0
V_OL = (V_DD − V_T)·(1 − √(1 − k_p/k_n))          (take the smaller root)
for k_p ≪ k_n:   V_OL ≈ (V_DD − V_T)·k_p/(2k_n)
```

Static current and power while the output is low:

```text
I_low = (k_p/2)(V_DD − |V_Tp|)²        P_stat = V_DD·I_low·(fraction of time output is low)
```

Design tension: a small k_p/k_n gives a low V_OL and low static power, but the PMOS is the only pull-up, so t_pLH is long; a large k_p speeds the rising edge but raises V_OL and the static power. And t_pHL is not as good as an inverter's either, because the pull-down has to fight the always-on PMOS.

### Worked example 4.3: a pseudo-NMOS inverter

NMOS W/L = 4 (k_n = 200 μA/V²), PMOS W/L = 1.5 (k_p = 30 μA/V²), so k_p/k_n = 0.15.

```text
V_OL = 4.2·(1 − √0.85) = 4.2·(1 − 0.92195) = 0.328 V
check: NMOS linear (0.328 < 4.2), PMOS saturated (V_SD = 4.67 V > 4.2 V)   ✓
approximation: 4.2·0.15/2 = 0.315 V (4 % low)
I_low = (30 μA/V²/2)·4.2² = 264.6 μA       P_stat = 5 V·264.6 μA = 1.32 mW
```

If the output is low half the time, 0.66 mW per gate: 1000 such gates burn 0.66 W even when idle. A numerical VTC (square law, no body effect) gives V_M = 2.32 V, V_IL = 1.39 V, V_IH = 2.67 V, so NM_L = 1.39 − 0.33 = 1.06 V and NM_H = 5 − 2.67 = 2.33 V: the low-side margin is about half that of the complementary inverter. With C_L = 50 fF, integrating the device currents gives t_pLH ≈ 492 ps (only 30 μA/V² of pull-up) and t_pHL ≈ 74 ps (to the middle of the 0.33–5 V swing): strongly asymmetric.

### Where pseudo-NMOS still makes sense

A wide **NOR** is the best case: its PDN is parallel (fast), whereas a complementary NOR needs a long PMOS stack. Pseudo-NMOS is therefore used for wide NORs, PLAs, decoders and ROM rows (chapter 10), often with the load gated off in standby; adaptive loads that are strengthened only when needed are a companion variant.

### DCVSL (differential cascode voltage switch logic)

DCVSL removes the static current while keeping NMOS-only logic networks:

- Two complementary NMOS pull-down networks: PDN1 implements G and PDN2 implements NOT G (both from true and complemented inputs).
- Two cross-coupled PMOS loads: M1 (from V_DD to node Out̄, gate driven by Out) and M2 (from V_DD to Out, gate driven by Out̄).

Operation: suppose the inputs change so that PDN1 turns on and PDN2 off. PDN1 pulls Out̄ down while M1 still conducts (a brief ratioed fight; PDN1 must be strong enough to win). Once Out̄ falls below V_DD − abs(V_Tp), M2 turns on and pulls Out up, which turns M1 off; Out̄ then goes fully to 0 and the static current stops. Result: rail-to-rail, complementary outputs for free (useful for the next DCVSL stage), no static power. Costs: both polarities of every input are required, the logic networks are duplicated (though they can share transistors, for example in XOR/XNOR), and the transition involves contention, so DCVSL is not faster than static CMOS for simple gates. Example: a DCVSL XOR/XNOR uses PDN1 = A·B̄ + Ā·B and PDN2 = A·B + Ā·B̄, and the two networks can share the transistors driven by A and Ā.

## Pass devices and transmission gates

### Pass-transistor logic (PTL)

In PTL the inputs drive sources/drains as well as gates. A transistor gated by S simply *passes* its source signal when S = 1. Examples with NMOS only:

- **2:1 multiplexer**: F = S·A + S̄·B with two NMOS, gated by S (passes A) and S̄ (passes B).
- **AND**: F = A·B: one NMOS gated by A passes B; a second NMOS gated by Ā passes 0 (GND).

The second device in the AND matters: every input combination must connect the output to some driven node, otherwise the output floats and keeps a stale value (a hidden dynamic node). PTL needs fewer transistors and smaller capacitances than static CMOS for functions such as multiplexers and XOR, but it has the problems below.

### Threshold drop with body effect

An NMOS passing a 1 (gate at V_DD, drain at V_DD) charges its source node only until V_GS = V_T, and the source *is* the output, so the body effect raises V_T as the output rises:

```text
V_out,max = V_DD − V_Tn(V_SB = V_out,max)
V_Tn(V_SB) = V_T0 + γ·(√(2|φ_F| + V_SB) − √(2|φ_F|))
```

This must be solved self-consistently. Example process: V_out = 5 − 0.8 − 0.5·(√(0.6 + V_out) − 0.775). Iterating (or by bisection): V_out,max = 3.57 V, where V_T has risen to 1.43 V. The NMOS passes a "weak 1" 1.43 V below V_DD. It passes a 0 perfectly (its source is then at GND, no drop). A PMOS behaves the other way round: strong 1, weak 0 (stuck at abs(V_Tp) above GND, plus body effect).

Consequences:

1. **Static current in the receiving inverter.** An INV-A driven by 3.57 V has its PMOS at V_SG = 1.43 V > abs(V_Tp) = 0.8 V, so it is weakly on. Solving the inverter numerically: output 0.07 V, static current 20 μA, so 100 μW wasted per receiving gate.
2. **Reduced noise margin and speed.** The high level is only 3.57 V, and the final approach to it is slow (subthreshold tail).
3. **Never drive a pass-transistor gate with a pass-transistor output.** If the gate of a second NMOS is at 3.57 V, its output can rise only to about 3.57 − V_T(V_out) = 2.30 V (solved self-consistently), below the inverter's V_M. Drops accumulate through gate connections; they do not accumulate along a series chain whose gates are all at V_DD (each device still stops at V_DD − V_T).

### Level restoration

Add a PMOS **level restorer** (keeper): its gate is driven by the output of the receiving inverter, its source is at V_DD and its drain at the pass-transistor output node X. When X is high (≈ 3.57 V) the inverter output is low, the PMOS turns on and pulls X to the full V_DD, eliminating the static current.

**Sizing constraint (ratio problem).** When the pass network now tries to pull X low, it must fight the restorer until X drops below the inverter's switching threshold V_M (2.5 V for INV-A). At V_X = 2.5 V, with the pass NMOS gate at V_DD and source at 0, the NMOS is linear with V_DS = 2.5 V and overdrive 4.2 V; the restorer PMOS is linear with V_SD = 2.5 V and overdrive 4.2 V. The current expressions are identical apart from k, so the condition I_n ≥ I_p is simply

```text
k_p,restorer ≤ k_n,pass      ⇒  (W/L)_p ≤ (k'_n/k'_p)·(W/L)_n = 2.5·(W/L)_n
```

This is the bare minimum (it ignores the resistance of whatever drives the pass transistor and any series pass devices); in practice the restorer is made much weaker (minimum width, often a long channel). A weak restorer still costs a little speed on both edges, and the circuit is ratioed again.

Other cures (companion): zero- or low-threshold pass transistors (if the process offers them; they leak), or using transmission gates.

### Complementary pass-transistor logic (CPL)

CPL uses only NMOS pass networks, takes both polarities of each input, produces both output polarities, and restores levels with an inverter at each output (often with cross-coupled PMOS restorers as above). Remarkably, the same four-transistor topology realises several functions just by permuting inputs (each output: one NMOS gated by B, one gated by B̄):

| Output | passed when B = 1 | passed when B = 0 | Function |
|---|---|---|---|
| AND | A | B (= 0) | A·B |
| NAND | Ā | B̄ (= 1) | NOT(A·B) |
| OR | B (= 1) | A | A + B |
| NOR | B̄ (= 0) | Ā | NOT(A + B) |
| XOR | Ā | A | A ⊕ B |
| XNOR | A | Ā | NOT(A ⊕ B) |

Advantages: modular cell design, small NMOS-only networks, low input capacitance, efficient XOR (adders, chapter 7). Disadvantages: dual-rail wiring, static current or restorers because of the V_T drop.

### Transmission gates (TG)

A **transmission gate** is an NMOS and a PMOS in parallel, with complementary gate signals (NMOS gate = C, PMOS gate = C̄). When C = 1 both conduct and the TG passes both levels fully: the NMOS carries a 0 well and the PMOS carries a 1 well. It needs four transistors per switch counting the inverter that makes C̄ (shared in practice).

**Resistance analysis.** Charge a node from 0 to V_DD through a TG (input at V_DD, C = 1). Let V_out rise from 0. Writing R = (V_DD − V_out)/I for each device (NMOS W/L = 2 with body effect, PMOS W/L = 5):

| V_out (V) | R_n (kΩ) | R_p (kΩ) | R_n ∥ R_p (kΩ) |
|---|---|---|---|
| 0 | 5.7 | 5.7 | 2.83 |
| 1 | 9.2 | 4.5 | 3.04 |
| 2 | 18.9 | 3.7 | 3.10 |
| 2.5 | 34 | 3.4 | 3.09 |
| 3 | 98 | 3.1 | 3.03 |
| 4 | off | 2.7 | 2.70 |
| 4.9 | off | 2.4 | 2.41 |

Why: the NMOS starts saturated and its resistance rises without bound as V_out approaches V_DD − V_Tn(V_out) ≈ 3.57 V, where it cuts off; the PMOS (source at V_DD, no body effect) starts saturated and moves into its linear region, its resistance falling. The parallel combination stays between 2.4 and 3.1 kΩ across the whole swing, so a TG is well modelled as a **constant resistor R_eq**. Check: integrating the current to charge 50 fF to 2.5 V takes 105 ps, equivalent to R_eq = 105 ps/(0.69·50 fF) = 3.06 kΩ. The discharging case is symmetric with the roles of the two devices swapped.

### TG multiplexer and TG XOR

- **2:1 TG multiplexer**: F = S·A + S̄·B with two TGs; TG1 passes A when S = 1, TG2 passes B when S = 0. Four transistors plus the inverter for S̄, full swing, and the select-to-output delay is just one TG resistance.
- **TG XOR (6 transistors)**: an inverter produces B̄. A TG controlled so that it conducts when B = 0 passes A to the output. Two further transistors form an inverter driven by A whose "supply" terminals are B (PMOS source) and B̄ (NMOS source). When B = 1 this pair is a normal inverter and outputs Ā (while the TG is off); when B = 0 the pair only connects the output to nodes that agree with the TG's value (A = 0: PMOS on, passes B = 0; A = 1: NMOS on, passes B̄ = 1). So F = A·B̄ + Ā·B. All four rows were checked exhaustively.

### Delay of TG chains and buffer insertion

A chain of n TGs, each R_eq, with capacitance C at every node, is an RC ladder. Its Elmore delay is

```text
t_p = 0.69·R_eq·C·(1 + 2 + … + n) = 0.69·R_eq·C·n(n + 1)/2      (quadratic in n)
```

Break it with a buffer (inverter pair) every m switches, each buffer having delay t_buf:

```text
t_p(m) = (n/m)·0.69·R_eq·C·m(m + 1)/2 + (n/m − 1)·t_buf
dt_p/dm = 0  ⇒  0.69·R_eq·C·n/2 = n·t_buf/m²  ⇒  m_opt = √(2·t_buf/(0.69·R_eq·C)) ≈ 1.7·√(t_buf/(R_eq·C))
```

Worked numbers: R_eq = 3 kΩ, C = 10 fF, n = 16, t_buf = 150 ps. Unbuffered: 0.69·30 ps·136 = 2.82 ns. m_opt = 1.7·√(150/30) = 3.8. Evaluating integer m: m = 2: 1.55 ns; m = 3: 1.31 ns; m = 4: 1.28 ns; m = 8: 1.64 ns. A buffer every 4 TGs more than halves the delay.

## Precharge and evaluation

### Dynamic logic principle

A dynamic gate stores its output on a capacitor and computes in two clock phases. In the basic n-type gate a PMOS precharge transistor M_p (gate = clock φ) connects the output to V_DD, an NMOS PDN implements the function, and an NMOS evaluation ("foot") transistor M_e (gate = φ) connects the PDN to GND.

- **Precharge (φ = 0):** M_p on, M_e off; the output charges to V_DD whatever the inputs are.
- **Evaluate (φ = 1):** M_p off, M_e on. If the PDN conducts, the output discharges to 0; otherwise it stays high, held only by its capacitance.

Once the output has discharged it cannot recharge until the next precharge (this answers the original check question below). Properties:

- Only N + 2 transistors (versus 2N); much smaller input capacitance (one NMOS per input).
- Full swing: V_OH = V_DD, V_OL = 0, and non-ratioed (precharge and evaluation never fight).
- No static current path, but a precharge every cycle; the output switches whenever it evaluates low, so the activity is higher than for static CMOS (see the power section).
- Faster: no PMOS in the logic, less capacitance, and no short-circuit current in the evaluation path.
- The switching threshold is effectively V_Tn: an input glitch above V_Tn during evaluation can discharge the output irreversibly, so NM_L ≈ V_Tn, which is low.
- Needs a clock, and minimum and maximum clock-frequency constraints.

A "footless" variant omits M_e when the inputs are guaranteed low during precharge (for example when they come from other precharged domino stages); this is faster but requires care.

### Charge leakage

During evaluation a high output is a floating node. Subthreshold current through the off PDN and the reverse-biased drain junction slowly discharge it. Example: C_L = 30 fF, leakage 1 nA (hot), allowed droop 0.5 V: t = C·ΔV/I = 30 fF·0.5 V/1 nA = 15 μs. The evaluation phase must be much shorter than this, which sets a **minimum clock frequency** (tens of kHz here, more with a safety margin); this conflicts with stopping clocks to save power. Cure: a **keeper (bleeder)**, a weak PMOS from V_DD to the output, either always on (pseudo-NMOS style, ratioed) or driven by the output of a feedback inverter so that it holds a high output but switches off once the output falls. Like the level restorer, it must be weak enough for the PDN to win.

### Charge sharing

The output's charge can redistribute onto internal nodes of the PDN that were discharged earlier, even when the PDN as a whole does not conduct. Take a dynamic NAND2: A on top (next to the output), B at the bottom, internal node X with capacitance C_a; output capacitance C_L. Pattern: during precharge A = 0 and B = 1 (X discharged to 0); during evaluation A = 1, B = 0. The PDN does not conduct, so the output should stay at V_DD, but M_A connects C_L to C_a.

Two cases:

```text
Case 1 (small C_a): M_A turns off before the voltages equalise, when V_X = V_DD − V_Tn(V_X)
        charge conservation: C_L·ΔV_out = C_a·(V_DD − V_Tn(V_X))
        ΔV_out = (C_a/C_L)·(V_DD − V_Tn(V_X))        valid if ΔV_out < V_Tn(V_X)
Case 2 (large C_a): the nodes equalise:  C_L·V_DD = (C_L + C_a)·V_out
        ΔV_out = V_DD·C_a/(C_a + C_L)                valid if ΔV_out ≥ V_Tn
Boundary: C_a/C_L = V_Tn/(V_DD − V_Tn)
```

### Worked example 4.4: how bad is charge sharing?

Example process: V_X at cut-off solves V_X = 5 − V_Tn(V_X): V_X = 3.57 V with V_Tn = 1.43 V. The boundary ratio is 1.43/3.57 = 0.40.

- **C_a = 10 fF, C_L = 30 fF** (ratio 0.33 < 0.40, case 1): ΔV_out = (10/30)·3.57 = 1.19 V, so V_out = 3.81 V. Check: 1.19 V < 1.43 V ✓, and V_out = 3.81 V is above V_X = 3.57 V, so M_A really is cut off. The equal-sharing formula would have given 1.25 V, close because we are near the boundary. The following static inverter (V_M = 2.5 V) still reads a 1, but most of the high-side noise margin is gone.
- **C_a = 30 fF, C_L = 30 fF** (ratio 1, case 2): ΔV_out = 5·30/60 = 2.5 V, so V_out = 2.5 V, exactly at the next inverter's threshold: the gate fails.

Rule of thumb: in case 1, ΔV_out ≈ (C_a/C_L)(V_DD − V_Tn), so keeping the drop well inside the next stage's noise margin needs C_a/C_L of a few tenths at most. Cures: precharge the critical internal nodes too (extra PMOS clocked by φ, costing area and capacitance), add a keeper, or reorder transistors so that internal nodes are rarely left discharged.

### Capacitive coupling and backgate coupling

A floating high dynamic node is easily disturbed. **Crosstalk**: a neighbouring wire falling couples ΔV = V_swing·C_c/(C_c + C_L) through the inter-wire capacitance C_c, so dynamic wires are kept short or shielded. **Backgate coupling**: when the dynamic node drives a static gate whose output (or internal stack node) switches, that gate's gate–drain and gate–source capacitances couple the transition back onto the dynamic node.

### Clock feedthrough

The precharge PMOS's gate–drain capacitance couples the clock edge onto the output. When φ rises at the start of evaluation (and the output is high and floating), the output is kicked *above* V_DD:

```text
ΔV ≈ V_DD·C_gd/(C_gd + C_L)
```

Example: C_gd = 1.5 fF, C_L = 30 fF: ΔV = 5·1.5/31.5 = 0.24 V. Large kicks can forward-bias the PMOS drain–well junction and inject minority carriers (risking latch-up or disturbing nearby dynamic nodes); a falling clock edge kicks the other way.

### The cascading problem

Connect the output of one n-type dynamic gate directly to an input of another. During precharge both outputs go high. When evaluation starts, the first gate's output is still high for a short time before (possibly) discharging. During that time it holds the second gate's input NMOS on, so the second gate may start discharging; and once a dynamic node has lost charge it cannot get it back. Result: the second output can end up wrongly low (or degraded) even though the final value of its input is 0.

The condition for correct cascading: **during evaluation, the inputs of an n-type dynamic gate may make only 0 → 1 transitions** (they must be low at the start of evaluation and either stay low or rise once). Outputs of n-type dynamic gates make 1 → 0 transitions, which violates this. Two classic cures follow.

### Domino logic

Place a static inverter after every n-type dynamic gate. During precharge the dynamic node is high, so the domino output (after the inverter) is **low**; during evaluation the output can only rise. Domino outputs therefore satisfy the 0 → 1 rule and can drive other domino stages directly. In a chain, evaluation ripples like falling dominoes: each stage switches once the previous one has.

Properties and limitations:

- **Only non-inverting functions** per stage (dynamic gate plus inverter = AND/OR form). Inverting functions require reorganising the logic (De Morgan, pushing inversions to the inputs or outputs of the domino block) or **dual-rail domino**, which computes both F and F̄ with two domino gates and needs both input polarities (like DCVSL, but precharged).
- The static inverter gives a low-impedance output and can be sized as a strong driver; skewing it (strong PMOS, V_M high) speeds the critical 0 → 1 transition. A keeper driven by the inverter output is easy to add.
- Each stage evaluates at most once per cycle, so the whole block must finish within the evaluation phase; the next precharge must be complete before evaluation restarts.
- Higher activity than static logic (see below) and continued sensitivity to charge sharing, leakage and coupling on the dynamic nodes.

### np-CMOS and zipper logic

**np-CMOS** alternates n-type and p-type dynamic stages instead of adding inverters:

- n-block: PMOS precharge (gate φ), NMOS PDN, NMOS foot (gate φ). Output precharged **high**, falls during evaluation.
- p-block: NMOS "pre-discharge" transistor to GND (gate φ̄), PMOS pull-up logic network, PMOS header to V_DD (gate φ̄). Output pre-discharged **low** while φ = 0 and may rise during evaluation (φ = 1).

An n-block output falls (1 → 0) during evaluation, which can only turn *on* the PMOS inputs of a p-block: a monotonic, safe transition. A p-block output rises (0 → 1), which is exactly what the next n-block needs. Hence n-blocks can drive p-blocks directly and vice versa; an n-block output that must feed another n-block (or the outside world) still goes through a static inverter, domino-style. Drawbacks: p-blocks are slower (PMOS logic), and the dynamic node of each stage drives the next stage's input directly, so noise margins are only about one threshold and the nodes are exposed to coupling.

**Zipper CMOS** is, as usually described, an np-CMOS variant in which the precharge transistors are driven by modified clock levels so that they remain very weakly conducting during evaluation, acting as built-in keepers against leakage and charge sharing (companion description; the details depend on the clock drivers). Combining np-CMOS stages with clocked output latches gives the NORA style of chapter 6.

## Power in logic gates

### Switching activity from signal probabilities

For a static gate the dynamic power is P = α_{0→1}·C_L·V_DD²·f, where α_{0→1} is the probability of a 0 → 1 output transition per clock cycle. If the output value in successive cycles is independent, with P(F = 1) = p₁ and P(F = 0) = p₀ = 1 − p₁:

```text
α_{0→1} = p₀·p₁ = p₁·(1 − p₁)        (maximum 1/4, at p₁ = 1/2)
```

With independent inputs of signal probabilities p_A, p_B:

```text
NOR2:  p₁ = (1 − p_A)(1 − p_B)
NAND2: p₁ = 1 − p_A·p_B
AND2:  p₁ = p_A·p_B            OR2: p₁ = 1 − (1 − p_A)(1 − p_B)
XOR2:  p₁ = p_A(1 − p_B) + (1 − p_A)p_B
```

**Dynamic (precharged) gates** behave differently: every evaluation that discharges the output is followed by a recharge in the next precharge, whatever the previous cycle did. So α_{0→1} = p₀ = P(output evaluates low), not p₀·p₁.

### Worked example 4.5: activity of NOR2, NAND2 and XOR2

(a) Random inputs, p_A = p_B = 1/2: NOR2 p₁ = 1/4, α = (1/4)(3/4) = 3/16; NAND2 p₁ = 3/4, α = 3/16; XOR2 p₁ = 1/2, α = 1/4 (the maximum). A dynamic NOR2 discharges whenever any input is 1: α = p₀ = 3/4, four times the static value. (An exhaustive enumeration of all pairs of successive input vectors confirms α = 3/16 for the static NOR2.)

(b) Skewed inputs, p_A = 0.3, p_B = 0.6:

```text
NOR2:  p₁ = 0.7·0.4 = 0.28          α = 0.28·0.72 = 0.202
NAND2: p₁ = 1 − 0.18 = 0.82         α = 0.82·0.18 = 0.148
XOR2:  p₁ = 0.3·0.4 + 0.7·0.6 = 0.54  α = 0.54·0.46 = 0.248
dynamic NOR2:  α = p₀ = 1 − 0.28 = 0.72
```

(c) Logic structure matters. A 4-input AND built as a chain of AND2 gates (((A·B)·C)·D) with random inputs: the gate outputs have p₁ = 1/4, 1/8, 1/16, so the total activity is 3/16 + 7/64 + 15/256 = 91/256 = 0.36. As a balanced tree (A·B)·(C·D): 3/16 + 3/16 + 15/256 = 111/256 = 0.43. The chain switches less on these (glitch-free) counts, but see glitching next.

(d) Input ordering changes internal-node activity. A NAND2's internal node X charges when the top input is 1 and the bottom 0, and discharges whenever the bottom input is 1. With input probabilities 0.2 and 0.5, the 0.2 input on top gives X a 0 → 1 rate of 0.083 per cycle; swapped, 0.133 (from the steady-state probability of X being high; a 10⁶-cycle Monte-Carlo run agrees). Put the input most likely to be 1 at the bottom.

### Glitching

The formulas above count only the final value per cycle. Because signals arrive at different times, a gate output can make spurious transitions (**glitches**) before settling, and each glitch costs C·V_DD² like a real transition. Glitches propagate and multiply through deep, unbalanced logic.

Example: a 4-input parity (XOR) function with all inputs switching simultaneously from 0000 to 1111 (the parity stays 0). With unit gate delays:

- **Chain** ((A ⊕ B) ⊕ C) ⊕ D: the first XOR sees both inputs change together and stays 0; the second XOR correctly changes to 1 (A ⊕ B ⊕ C = 1), one transition; but the output XOR sees D change one gate delay before the second XOR's output arrives, so a unit-delay simulation shows it going 0 → 1 → 0: two wasted transitions on a node that should never move.
- **Tree** (A ⊕ B) ⊕ (C ⊕ D): all paths have equal length, and the simulation counts zero transitions anywhere.

Cures: balance path delays (trees instead of chains, as here, even if the tree has more glitch-free activity), reduce logic depth (pipelining), and avoid feeding late signals into wide, early-evaluating structures. Dynamic logic is glitch-free by construction (each node switches at most once per evaluation), which partly offsets its higher activity.

## Choice and layout

### Choosing a logic style

| Style | Transistors (N inputs) | Static power | Swing | Strengths | Weaknesses |
|---|---|---|---|---|---|
| Static complementary | 2N | none | rail to rail | robust, ratioless, easy to design | large PMOS, slow for high fan-in |
| Pseudo-NMOS | N + 1 | yes (output low) | V_OL > 0 | compact, fast wide NOR | ratioed, static power, lower NM_L |
| DCVSL | ~2N + 2 | none | rail to rail | dual-rail outputs, no PMOS logic | needs complements, contention |
| NMOS pass / CPL | few | possible (V_T drop) | degraded high | efficient mux/XOR | restoration needed, dual rail (CPL) |
| Transmission gate | 2 per switch + inverters | none | rail to rail | good mux/XOR, constant R | quadratic chain delay, needs C̄ |
| Dynamic / domino | N + 2 (+2) | none (precharge activity) | rail to rail | fast, small input C | clock, charge sharing, leakage, NM ≈ V_T, non-inverting (domino) |

Static complementary CMOS is the default because it is robust and easy to automate; the other styles are used where a specific advantage matters (decoders, adders, datapaths, very high speed).

### Layout: sharing diffusion with an Euler path

In a "line-of-diffusion" layout each network (PDN, PUN) is one horizontal strip of diffusion, crossed by vertical polysilicon gate lines, one per input, in the same order for both strips. Two transistors that are adjacent along a strip share a source/drain region, which saves area and diffusion capacitance; if the strip has to be broken, a gap (and extra area and capacitance) appears.

Graph formulation: draw each network as a graph whose vertices are circuit nodes and whose edges are transistors, labelled by input. An unbroken strip corresponds to an **Euler path** (a path traversing every edge exactly once). Because the poly lines run through both strips, the **same input sequence** must be an Euler path in both the PDN graph and the PUN graph. Euler's criterion: a connected graph has an Euler path if and only if it has zero or two vertices of odd degree.

Procedure: (1) draw both graphs; (2) list candidate input orders (a path must start at an odd-degree vertex if there is one); (3) find an order valid in both; (4) lay out the gate columns in that order and wire the shared nodes (output, supply) with metal.

### Worked example 4.6: Euler path for F = NOT(A·B + C·D)

PDN: (A series B) in parallel with (C series D). Nodes: Out, x (between A and B), y (between C and D), GND. Edges: A: Out–x, B: x–GND, C: Out–y, D: y–GND. Every vertex has degree 2, so Euler circuits exist.

PUN (dual): (A ∥ B) in series with (C ∥ D). Nodes: V_DD, z, Out. Edges: A and B: V_DD–z; C and D: z–Out. Degrees: V_DD 2, z 4, Out 2, again all even.

Try the order A, B, D, C:

```text
PDN:  Out –A– x –B– GND –D– y –C– Out          valid (ends where it started)
PUN:  z –A– V_DD –B– z –D– Out –C– z            valid
```

Not every order works: A, B, C, D is a valid PUN path (z–A–V_DD–B–z–C–Out–D–z) but not a PDN path (after A, B the path is at GND, and C does not touch GND). An exhaustive search over all 24 orders finds 8 that are valid in both graphs (for example A B D C, A C D B, B A C D). With A, B, D, C, both diffusion strips are unbroken: the PDN strip reads [Out] A [x] B [GND] D [y] C [Out] and the PUN strip reads [z] A [V_DD] B [z] D [Out] C [z]; the two Out regions of the PDN strip and the two z regions of the PUN strip are joined by metal.

## Common mistakes / exam traps

- Putting PMOS devices in the PDN or NMOS in the PUN, or forgetting that a single complementary stage can only be inverting.
- Building the PUN as a copy of the PDN instead of its dual (series ↔ parallel).
- Sizing every transistor in a gate the same: size each network so that its *worst-case* path matches the reference resistance; a device shared by paths of different lengths must satisfy the longest one (see transistor A in example 4.1).
- Using one V_M for a multi-input gate: it depends on which inputs switch.
- In the Elmore sum, multiplying each resistance by the *wrong* capacitances: R_j multiplies every capacitance whose path to the rail passes through R_j (all nodes above it).
- Putting the late input at the bottom of a stack, or making the top transistor the widest in progressive sizing (it is the bottom one).
- Pseudo-NMOS: assuming the NMOS is saturated at V_OL (it is linear; the PMOS is saturated); forgetting that the static current flows only when the output is low.
- Pass transistors: writing V_out = V_DD − V_T0 and forgetting the body effect; chaining a pass output into another pass transistor's *gate*; leaving an input combination that floats the output.
- Sizing a level restorer or keeper too strong: the logic must win the fight.
- Charge sharing: using V_DD·C_a/(C_a + C_L) without checking whether the transistor cuts off first (and vice versa).
- Activity: using p₀·p₁ for a dynamic gate (it is p₀); forgetting glitches; counting both edges as power-consuming transitions.
- Cascading dynamic gates directly (n into n) or claiming domino can implement an inverting function in one stage.
- Euler paths: the same input order must work in both networks.

## Summary / cheat sheet

```text
Static CMOS:  PDN (NMOS) conducts for F = 0; PUN = dual (series ↔ parallel) conducts for F = 1; inverting only
Sizing:       worst-case path resistance = reference inverter's;  k devices in series → each k× wider
              NAND_N: NMOS N·Wn, PMOS Wp;  NOR_N: NMOS Wn, PMOS N·Wp  (NAND preferred)
Elmore:       τ_i = Σ_k C_k R_ik;  stack: τ = Σ_j R_j·(capacitance above j incl. C_L);  t_p = 0.69 τ
              equal R, C: τ = RC·N(N−1)/2 + N·R·C_L  → quadratic in fan-in
              late input nearest output; widest device nearest the rail; restructure if fan-in > ~4
Pseudo-NMOS:  V_OL = (V_DD − V_T)(1 − √(1 − k_p/k_n)) ≈ (V_DD − V_T)k_p/(2k_n)
              P_stat = V_DD·(k_p/2)(V_DD − |V_Tp|)² while output low
Pass NMOS:    V_out,max = V_DD − V_Tn(V_out,max);  V_T(V_SB) = V_T0 + γ(√(2φ_F + V_SB) − √(2φ_F))
Restorer:     must lose the fight: k_p ≤ k_n,pass at V_X = V_M (symmetric case), in practice much weaker
TG:           R_eq ≈ constant over the swing; chain t_p = 0.69 R C n(n+1)/2;  m_opt ≈ 1.7√(t_buf/(RC))
Dynamic:      precharge φ = 0, evaluate φ = 1; inputs may only rise during evaluation
Charge share: ΔV = (C_a/C_L)(V_DD − V_Tn(V_X)) if ΔV < V_Tn;  else ΔV = V_DD·C_a/(C_a + C_L)
Feedthrough:  ΔV ≈ V_DD·C_gd/(C_gd + C_L);  leakage hold time t = C·ΔV/I_leak
Activity:     static α = p₀p₁;  dynamic α = p₀;  P = α C V_DD² f;  glitches add, balance paths
Euler path:   same input order must be an Euler path of PDN and PUN graphs (0 or 2 odd vertices)
```

## Check yourself

If a dynamic output is discharged during evaluate, can a later input change make it high before precharge? Not in the ideal ordinary precharge/evaluate scheme.

(Elaboration: in evaluation the only path to V_DD, the precharge PMOS, is off, so nothing can recharge the node until the next precharge phase. This is exactly why the inputs must be monotonic, 0 → 1 only, during evaluation, and why direct n-to-n cascading fails.)

### Practice problems

**Problem 1 (construction and sizing).** Design the static CMOS gate F = NOT((A + B)·(C + D)) (an OAI22). Give the PDN, the PUN, the transistor count and the W/L of every device for drive equal to the reference inverter (NMOS 2, PMOS 5).

**Solution.** PDN: (A ∥ B) in series with (C ∥ D). PUN (dual): (A series B) in parallel with (C series D). Count: 8. Worst-case PDN path: one of A/B in series with one of C/D, two devices, so every NMOS has W/L = 4. Worst-case PUN path: A–B or C–D, two devices, so every PMOS has W/L = 10. Check: F = 0 needs (A or B) and (C or D); then the PUN needs both A and B low or both C and D low, which is impossible at the same time ✓.

**Problem 2 (data-dependent threshold).** The sized NOR2 has NMOS W/L = 2 each and PMOS W/L = 10 each. Estimate V_M when both inputs switch together using the "parallel = sum, series = half" approximation, and explain whether V_M is higher or lower when only one input switches.

**Solution.** Both switching: k_n = 2·(50·2) = 200 μA/V², k_p = (20·10)/2 = 100 μA/V², r = √0.5 = 0.707, V_M = (0.8 + 0.707·4.2)/1.707 = 2.21 V. (A numerical stack solution gives 2.17 V.) With only one input switching, only one NMOS pulls down against the PMOS stack, so the pull-down is weaker and V_M is higher; a numerical solution gives 2.79 V when the input on the PMOS next to V_DD switches and 2.64 V for the one next to the output. This is the mirror image of the NAND2 behaviour.

**Problem 3 (Elmore and ordering).** A NAND3 pull-down has R = 1.5 kΩ per transistor, 5 fF at each internal node and C_L = 30 fF. Compute the worst-case t_pHL. What is t_pHL if the input on the top transistor is the last to arrive?

**Solution.** Worst case (bottom input last, internal nodes charged): τ = R(C₁ + C₂ + C_L) + R(C₂ + C_L) + R·C_L = 1.5 kΩ·(40 + 35 + 30) fF = 157.5 ps, t_p = 0.69·157.5 = 109 ps. Top input last: internal nodes already discharged, τ ≈ 3R·C_L = 135 ps, t_p = 93 ps. Ordering alone saves 15 %.

**Problem 4 (pseudo-NMOS design).** A pseudo-NMOS inverter has an NMOS with W/L = 3. Choose the PMOS W/L so that V_OL = 0.25 V. Then compute the static current and the power when the output is low.

**Solution.** From k_n[(4.2)(0.25) − 0.25²/2] = (k_p/2)(4.2)²: k_p/k_n = 1 − (1 − V_OL/4.2)² = 1 − (0.9405)² = 0.1155. k_n = 150 μA/V², so k_p = 17.3 μA/V² and (W/L)_p = 17.3/20 = 0.87 (in practice a minimum-width device with a longer channel). I_low = (17.3 μA/V²/2)·4.2² = 153 μA, P = 0.76 mW. Check: V_OL = 4.2·(1 − √(1 − 0.1155)) = 0.25 V ✓.

**Problem 5 (threshold drop).** In a 3.3 V process with V_T0 = 0.5 V, γ = 0.4 V^½ and 2|φ_F| = 0.7 V, an NMOS pass transistor with its gate at V_DD passes a 1. Find the output level. Will a receiving inverter with abs(V_Tp) = 0.5 V draw static current?

**Solution.** Solve V = 3.3 − [0.5 + 0.4(√(0.7 + V) − √0.7)]. Iterating from V = 2.8: V_T = 0.5 + 0.4(1.871 − 0.837) = 0.914 → V = 2.386; V_T = 0.5 + 0.4(1.757 − 0.837) = 0.868 → V = 2.432; this converges to V = 2.427 V (V_T = 0.873 V). The receiving PMOS sees V_SG = 0.87 V > 0.5 V, so it is on and static current flows: a level restorer or a TG is needed.

**Problem 6 (charge sharing with two internal nodes).** A dynamic NAND3 (inputs A top, B middle, C bottom) has C_L = 40 fF and 6 fF at each of the two internal nodes, which were discharged during precharge. In evaluation A = B = 1 and C = 0. Use the example process (V_X at cut-off = 3.57 V, V_Tn there = 1.43 V). Find the output voltage.

**Solution.** Both internal nodes can be charged through A and B until they reach V_DD − V_Tn ≈ 3.57 V (both transistors have their gates at V_DD and cut off at the same source voltage). Total shared capacitance 12 fF; C_a/C_L = 0.3 < 0.40 (case 1). ΔV_out = 0.3·3.57 = 1.07 V, so V_out = 3.93 V. Check: ΔV < 1.43 V ✓ and V_out > 3.57 V, so the transistors indeed cut off ✓. The next inverter (V_M = 2.5 V) still reads 1, with the margin reduced to about 1.4 V; a keeper or internal-node precharge would restore it.

**Problem 7 (activity).** F = A·B + C with independent inputs, p_A = 0.5, p_B = 0.4, p_C = 0.2. Compute α_{0→1} for (a) a static CMOS implementation of F, (b) the dynamic node and the output of a domino gate implementing F.

**Solution.** p₁ = 1 − (1 − p_A·p_B)(1 − p_C) = 1 − 0.8·0.8 = 0.36. (a) α = 0.36·0.64 = 0.230. (b) The dynamic node is precharged high and discharges when F = 1, so it is recharged with probability p(F = 1) = 0.36 per cycle: α = 0.36. The domino output (after the inverter) is reset low in every precharge and rises when F = 1, so it also has α = 0.36. Domino costs about 1.6 × the static switching here (plus the clock load).

**Problem 8 (Euler path).** Find a common Euler path for F = NOT(A·(B + C) + D·E) and write both diffusion strips.

**Solution.** PDN: [A series (B ∥ C)] ∥ [D series E]. Nodes Out, x (below A), y (below D), GND; edges A: Out–x, B: x–GND, C: x–GND, D: Out–y, E: y–GND. PUN (dual): [A ∥ (B series C)] in series with [D ∥ E]. Nodes V_DD, w (between B and C), z, Out; edges A: V_DD–z, B: V_DD–w, C: w–z, D: z–Out, E: z–Out. Order A, D, E, C, B: PDN x –A– Out –D– y –E– GND –C– x –B– GND ✓; PUN V_DD –A– z –D– Out –E– z –C– w –B– V_DD ✓. Strips: PDN [x] A [Out] D [y] E [GND] C [x] B [GND]; PUN [V_DD] A [z] D [Out] E [z] C [w] B [V_DD]. (A search of all 120 orders finds 6 valid ones; B C E D A is another.)

**Problem 9 (TG chain).** Twelve transmission gates in series, each R_eq = 4 kΩ with 8 fF per node, carry a signal; a buffer costs 120 ps. Find the unbuffered delay, the optimum spacing and the resulting delay.

**Solution.** Unbuffered: 0.69·4 kΩ·8 fF·(12·13/2) = 0.69·32 ps·78 = 1.72 ns. m_opt = 1.7·√(120/32) = 3.3. With n = 12: m = 3 gives 4 segments of 0.69·32·6 = 132.5 ps plus 3 buffers: 530 + 360 = 890 ps; m = 4 gives 3·(0.69·32·10) + 2·120 = 662 + 240 = 902 ps. Choose m = 3: 0.89 ns, about half the unbuffered delay.

**Problem 10 (concept).** Why can a single domino stage not implement F = NOT(A·B)? Give two ways to obtain it in a domino block.

**Solution.** A domino stage is a dynamic gate (output precharged high, discharged when A·B = 1) followed by an inverter, so its output equals A·B: non-inverting. An inverting output would have to fall during evaluation, which would violate the 0 → 1 rule for the next domino stage, and it would start high after precharge. Options: (1) dual-rail domino, computing NOT(A·B) = Ā + B̄ as a second domino gate fed by complemented inputs; (2) restructure so that the inversion happens at the block's primary inputs or after its final output (with a static gate outside the domino chain).

## Paired lab

Evaluate static CMOS pull-up/pull-down duals. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/04-combinational.py)
- [Rust](../examples/rust/04-combinational.rs)
