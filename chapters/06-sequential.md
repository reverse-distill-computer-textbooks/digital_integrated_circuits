# 6. Designing Sequential Logic Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

Unless stated otherwise, worked numbers use an illustrative long-channel square-law process chosen for these notes: V_DD = 2.5 V, V_Tn = |V_Tp| = 0.5 V, k'_n = 100 µA/V², k'_p = 40 µA/V², no body effect, no velocity saturation. They show the method, not the values of a real process.

## Learning goals

After working through this chapter you should be able to:

- Distinguish static from dynamic storage, latches from edge-triggered registers, and positive from negative latches, and read their behaviour off a waveform.
- Explain bistability with the cross-coupled inverter VTCs, derive the regeneration time constant, and compute how long a metastable node takes to resolve.
- Analyse SR flip-flops (including the ratioed sizing of a CMOS clocked SR flip-flop), multiplexer/transmission-gate latches, master–slave registers, C²MOS and TSPC registers, and derive setup time, hold time and clock-to-Q delay from the transistor-level circuit.
- Explain clock overlap and race-through, why two-phase non-overlapping clocks, C²MOS and TSPC were introduced, and the non-inverting-logic rule for C²MOS pipelines and NORA-CMOS.
- Write and use the timing equations of a pipeline, including clock skew, latch-based time borrowing and pulsed latches.
- Compute the hysteresis of a CMOS Schmitt trigger, the pulse width of a monostable and the period of ring and relaxation oscillators.

## State and sampling

A **combinational** circuit's outputs depend only on its present inputs. A **sequential** circuit's outputs also depend on stored state, its record of the past. The standard synchronous model (a finite-state machine) is a bank of registers holding the state, combinational logic that computes the next state and outputs, and a clock that tells the registers when to take the new state.

**Static versus dynamic storage.**

- **Static** storage holds its value with positive feedback (regeneration) as long as power is applied. It is robust against leakage and noise and works at any clock frequency, including a stopped clock.
- **Dynamic** storage holds its value as charge on a capacitor (often a gate capacitance) isolated by off transistors. It is smaller and faster but leaks away in milliseconds or less, so it needs a minimum clock rate (or refresh), and the high-impedance node is sensitive to noise.

**Latch versus register.**

- A **latch** is level-sensitive. A **positive latch** is *transparent* (output follows input) while the clock is high and *holds* while the clock is low; a **negative latch** is transparent while the clock is low.
- A **register** (edge-triggered flip-flop) samples its input only at a clock edge; a positive-edge register copies D to Q at the rising edge and holds Q otherwise. The usual CMOS construction is a negative latch (master) followed by a positive latch (slave).
- Terminology varies between books: some call every bistable a "flip-flop", others reserve that word for edge-triggered elements. These notes use *latch* (level-sensitive) and *register* (edge-triggered).

**Timing parameters** (defined for a positive-edge register):

- **Setup time t_su:** how long before the clock edge D must be stable.
- **Hold time t_hold:** how long after the clock edge D must remain stable.
- **Clock-to-Q delay t_c-q:** delay from the clock edge to a valid Q (maximum value t_c-q; minimum, or contamination, value t_c-q,cd).
- For a latch, the **D-to-Q delay t_d-q** applies when data arrives while the latch is transparent.

With these, a register-to-register path through logic with maximum delay t_logic and minimum delay t_logic,cd must meet

```text
Setup (max delay):  T ≥ t_c-q + t_logic + t_su
Hold  (min delay):  t_c-q,cd + t_logic,cd ≥ t_hold
```

The hold condition does not contain T. A hold violation cannot be fixed by slowing the clock; it is fixed by adding delay to the short path. (Clock skew is added to both conditions in the pipelining section.)

## Static storage

### Bistability and the regenerative loop

Connect two inverters in a ring: V_i2 = V_o1 and V_i1 = V_o2. Plot inverter 1's VTC V_o1 = f(V_i1) and, on the same axes, inverter 2's VTC mirrored about the diagonal. The curves cross at three points:

- **A and B** (one output at V_OL, the other at V_OH): **stable**. At these points both inverters have gain magnitude well below 1, so a small disturbance is attenuated as it goes round the loop and the circuit returns to the point.
- **C** (both nodes at the switching threshold V_M): **metastable**. Here each inverter has gain magnitude |A| > 1, so the loop gain A² > 1 and any small deviation is amplified until the circuit reaches A or B.

The rule: an operating point of the loop is stable when the product of the gains around the loop is below 1 and unstable when above 1. Bistable circuits are built so that there is exactly one high-gain point between two low-gain points.

**To write a new state** the circuit must be pushed past C, either by **overpowering** the feedback (forcing a node beyond V_M, as in SR flip-flops and ratioed latches) or by **cutting** the feedback while new data are applied (as in multiplexer/clocked latches).

**Regeneration time constant (derivation).** Model each inverter near C by a transconductance g_m, an output resistance R_o (gain A = g_m·R_o) and a node capacitance C. With v1, v2 the small-signal deviations from V_M:

```text
C·dv1/dt = −g_m·v2 − v1/R_o
C·dv2/dt = −g_m·v1 − v2/R_o
Subtract:  C·d(v1 − v2)/dt = (g_m − 1/R_o)·(v1 − v2)
⇒ v_d(t) = v_d(0)·e^{t/τ},   τ = C/(g_m − 1/R_o) = R_o·C/(A − 1) ≈ C/g_m  for A ≫ 1
```

The difference grows exponentially: the circuit is an amplifier with positive feedback. Example: C = 10 fF, g_m = 0.5 mS, R_o = 40 kΩ (A = 20) gives τ = 400 ps/19 = 21 ps, close to C/g_m = 20 ps.

### Metastability

If D changes inside the setup–hold window, the internal loop can be left near C with only a tiny imbalance ΔV_0. Because the deviation grows as e^{t/τ}, the time to reach a valid level ΔV_f is

```text
t_resolve = τ · ln(ΔV_f / ΔV_0)
```

There is no upper bound: the smaller ΔV_0, the longer the wait, so the probability of still being undecided after a time t falls as e^{−t/τ} but never reaches zero.

**Worked example 1 (resolution time).** τ = 30 ps, initial imbalance 1 mV, valid level V_DD/2 = 1.25 V away from the metastable point:

```text
t_resolve = 30 ps × ln(1.25 V / 1 mV) = 30 ps × ln 1250 = 30 ps × 7.13 = 214 ps
```

Check: each additional τ of waiting multiplies the tolerable smallness of ΔV_0 by e. With a 10 µV imbalance the time grows by τ·ln 100 = 138 ps to 352 ps.

For an asynchronous input sampled at clock frequency f_clk with data transitions at f_data, the standard estimate of the mean time between failures when a time t_r is allowed for resolution is

```text
MTBF = e^{t_r/τ} / (T_0 · f_clk · f_data)        (T_0 = effective width of the vulnerable window)
```

With τ = 30 ps, T_0 = 20 ps, f_clk = 500 MHz, f_data = 50 MHz and t_r = 1.5 ns: e^{50} = 5.2·10²¹, denominator 5·10⁵ s⁻¹, MTBF ≈ 1·10¹⁶ s. The exponential makes allowing more time (a synchronizer: two registers in series) extremely effective. Synchronizers and arbiters are treated in [Chapter 9](09-timing.md).

### SR flip-flops

The simplest bistable with inputs is the **SR (set–reset) latch** of two cross-coupled NOR gates: Q = NOR(R, Q̄), Q̄ = NOR(S, Q).

| S | R | Q (next) | Comment |
|---|---|---|---|
| 0 | 0 | Q (hold) | feedback holds the state |
| 1 | 0 | 1 | set |
| 0 | 1 | 0 | reset |
| 1 | 1 | Q = Q̄ = 0 | forbidden: outputs not complementary; releasing S and R together leaves the loop at C → race/metastability |

A NAND version uses active-low inputs (S̄ = R̄ = 0 is forbidden, both outputs 1). A **clocked SR latch** gates S and R with the clock so the latch responds only while CLK = 1.

**CMOS clocked SR flip-flop (ratioed).** A compact transistor-level version uses a pair of cross-coupled inverters (Q and Q̄ nodes) plus, on each side, two series NMOS transistors to ground: on the Q̄ side, one gated by CLK and one by S; on the Q side, one gated by CLK and one by R. To set the latch from Q = 0, the series pair must pull Q̄ low against the PMOS of the inverter that is holding Q̄ high, at least until Q̄ falls below the switching threshold V_M of the inverter driving Q; regeneration then completes the flip. This is a **ratioed** circuit: the transistor sizes decide whether it works.

**Worked example 2 (SR sizing).** Holding PMOS (W/L)_p = 2 with its gate at Q = 0 V; two series NMOS with gates at V_DD; target: pull Q̄ to V_M = 1.25 V.

```text
At V(Q̄) = 1.25 V:
  NMOS pair: V_GS − V_Tn = 2.0 V > V_DS → linear region
  PMOS:      |V_GS| − |V_Tp| = 2.0 V > |V_DS| = 1.25 V → linear region
Two equal series devices in the square-law model act exactly like one device of (W/L)/2.
Both devices have the same overdrive (2.0 V) and the same |V_DS| (1.25 V), so equal currents need
  k'_n·(W/L)_n,eq = k'_p·(W/L)_p  ⇒  (W/L)_n,eq = (40/100) × 2 = 0.8
  ⇒ each series NMOS (W/L) ≥ 1.6
```

Check by numerical solution of the full series stack: with (W/L) = 1.6 each, V(Q̄) = 1.250 V; with 2.0 each, 1.00 V; with 1.2 each, 1.57 V (fails). In practice designers add margin, because velocity saturation, body effect in the series stack and process corners all move the answer, and a pulled-down node is only half the job: the opposite inverter must then flip.

### Multiplexer-based static latches

The most common static latch cuts the feedback while writing: a 2:1 multiplexer selects D while the latch is transparent and the latch's own output (through the feedback inverter) while it holds.

```text
Positive latch:  Q = CLK·D + CLK̄·Q        (transparent when CLK = 1)
Negative latch:  Q = CLK̄·D + CLK·Q        (transparent when CLK = 0)
```

**Transmission-gate implementation.** The input TG (on when transparent) drives the storage node X, followed by an inverter to the output; a feedback inverter plus a second TG (on when holding) closes the loop back to X. The two TGs are driven by opposite clock polarities, so exactly one conducts. Because the feedback is opened during writing, nothing has to be overpowered: the latch is not ratioed. Cost: 4 clocked transistors per latch, which makes the clock load large, and the need for both CLK and CLK̄.

**Reduced-clock-load variant.** Replacing the TGs by single NMOS pass transistors halves the clock load, but an NMOS passes a high level only up to V_DD − V_Tn (with body effect, even less). The degraded high must still exceed the inverter's switching threshold, and it causes static current in the following inverter. A further simplification keeps the feedback permanently connected through a weak inverter that the input must overpower; that version is ratioed again and its write path must be sized to win.

### Master–slave registers: setup, hold and clock-to-Q derived from the circuit

Cascading a negative latch (master) and a positive latch (slave) gives a positive-edge-triggered register. While CLK = 0 the master is transparent and tracks D; the slave holds the previous value. At the rising edge the master closes, capturing D, and the slave opens, passing the captured value to Q. While CLK = 1, D changes are blocked by the closed master.

**Transistor-level circuit used for the derivation** (static, TG-based):

```text
Master (transparent when CLK = 0):
  D → I1 (inverter) → T1 (TG, on when CLK = 0) → node X → I2 → node QM
  feedback: QM → I3 → T2 (TG, on when CLK = 1) → node X
Slave (transparent when CLK = 1):
  QM → T3 (TG, on when CLK = 1) → node Y → I4 → Q
  feedback: Q → I5 → T4 (TG, on when CLK = 0) → node Y
```

Let t_pd,inv be one inverter delay and t_pd,tx one TG delay.

- **Setup time.** Before the rising edge, the new D must have travelled through I1 and T1 to X, through I2 to QM, and through I3 to the input of T2. If it has not reached T2's input when T2 turns on, the feedback inverter drives the old value onto X and fights the new one, possibly flipping the latch back or leaving it metastable. Hence

  ```text
  t_su = 3·t_pd,inv + t_pd,tx      (I1, I2, I3 plus T1)
  ```

- **Hold time.** After the rising edge T1 turns off. A D change must not reach X before that, and it has to pass I1 and T1 first, so with ideal (simultaneous, sharp) CLK and CLK̄ the hold time is about zero, or even negative. A delay between CLK and its locally generated CLK̄ keeps T1 partly on after the edge and makes the hold time positive.
- **Clock-to-Q delay.** QM is already valid at the edge, so Q only waits for T3 to turn on and I4 to switch:

  ```text
  t_c-q = t_pd,tx + t_pd,inv
  ```

**Worked example 3.** With t_pd,inv = 30 ps and t_pd,tx = 25 ps: t_su = 3 × 30 + 25 = 115 ps, t_c-q = 25 + 30 = 55 ps, t_hold ≈ 0. The register overhead in a cycle is t_su + t_c-q = 170 ps. Notice the asymmetry: the setup time is long because the feedback node must also settle, which is the price of clocked (non-ratioed) feedback.

**Clock overlap in the static register.** Real CLK and CLK̄ overlap for a short time because of the inverter that makes CLK̄ and different wire delays. During a 1-1 overlap (both CLK and CLK̄ high) the NMOS halves of T1 and T3 are both on; during 0-0 the PMOS halves are both on. If the overlap lasts longer than the D-to-Q path through the master and slave, data can race straight through. This is the problem the following circuits address.

### C²MOS registers (clocked CMOS)

A **C²MOS stage** is an inverter with a clocked transistor in each half: from V_DD, a PMOS driven by the data then a PMOS driven by a clock; from ground, an NMOS driven by the data then an NMOS driven by the opposite clock. When both clock transistors are on, the stage is an inverter; when both are off, its output floats and holds its charge (dynamic storage).

```text
Master (transparent when CLK = 0): clock PMOS gate = CLK,  clock NMOS gate = CLK̄,  output M = D̄
Slave  (transparent when CLK = 1): clock PMOS gate = CLK̄,  clock NMOS gate = CLK,  output Q = M̄ = D
```

**Insensitivity to clock overlap.** Consider each overlap case:

- **0-0 overlap** (CLK = CLK̄ = 0): in both stages only the PMOS clock device is on, so both stages can only pull up. A D change can propagate through the master only as a rising M (D falling). A rising M would need the slave to pull Q down, but the slave's pull-down is off. Q cannot change.
- **1-1 overlap** (CLK = CLK̄ = 1): both stages can only pull down. A rising D makes M fall, which would need the slave to pull Q up, but the slave's pull-up is off. Q cannot change.

So no data transition can race from D to Q during an overlap of any length, provided the clock edges are fast. With slow clock edges there is an interval in which both clock transistors of a stage are partly on, and the argument fails; C²MOS therefore needs sharp clock edges, not non-overlapping ones. A switch-level simulation of the register (written for these notes) confirms that Q holds through both overlap types, whereas a TG register with the same overlap passes the new D straight to Q.

**Pipelines of C²MOS registers: the non-inverting rule.** During a 1-1 overlap at the rising edge, the slave of a launching register can only pull its Q *down*, and the master of the next register can only capture a *rising* input (it can only pull its output down). If the logic between them is non-inverting, a falling Q arrives at the next register as a falling D, which cannot be captured. If the logic inverts, the falling Q becomes a rising D, which the next master captures inside the overlap: a race. Hence the rule: **a C²MOS pipeline is race-free if the logic between registers is non-inverting** (an even number of inversions). An exhaustive switch-level check over all initial states (for these notes) found no failures with non-inverting logic and failures in 4 of 16 cases with an inverter between the registers.

**Pseudo-static C²MOS.** Adding a weak feedback inverter (or a clocked feedback C²MOS stage) to each latch makes the register static, at the cost of area and a small write contention.

## Dynamic storage

### Dynamic latches and registers

The simplest dynamic latch is a TG (or a single NMOS pass transistor) followed by an inverter: when the TG is on, the inverter's input capacitance charges to D; when it is off, the charge holds the value. A dynamic master–slave register is two such latches on opposite clock phases:

```text
D → T1 (on when CLK = 0) → node X (storage) → I1 → QM → T2 (on when CLK = 1) → node Y → I2 → Q
```

Timing from the circuit: setup t_su ≈ t_pd,tx (X must be charged before T1 closes; strictly QM should also settle, or the slave starts from a moving input and t_c-q grows), hold ≈ 0 with ideal clocks, and t_c-q = t_pd,tx + t_pd,inv. It uses 8 transistors (two TGs, two inverters) against 16 or more for the static version, and has a small setup time because there is no feedback node to settle.

The C²MOS register above is also dynamic unless feedback is added.

### Problems of dynamic nodes

**Leakage and the minimum clock frequency.** Junction leakage of the pass transistor's diffusion and subthreshold current discharge the storage node. The time before the voltage droops by ΔV is t_hold,max = C·ΔV/I_leak.

**Worked example 4 (leakage and feedthrough).**

```text
Leakage:   C = 5 fF, I_leak = 10 pA, tolerable droop 0.5 V
           t = 5 fF × 0.5 V / 10 pA = 250 µs
           A node is left floating for up to half a clock period, so T/2 ≤ 250 µs ⇒ f ≥ 2 kHz.
Clock feedthrough: coupling capacitance from the clock line to the node C_c = 0.5 fF,
           node capacitance 5 fF, clock swing 2.5 V
           ΔV = 2.5 V × 0.5/(0.5 + 5) = 0.23 V
```

Check: 0.23 V is a meaningful fraction of the noise margin, and it adds to any droop. Doubling the node capacitance halves both the feedthrough step and the leakage slope, at a cost in speed.

Other hazards of a floating node:

- **Charge sharing** with internal nodes of the following logic or with a pass transistor's other side when it turns on (analysed for dynamic gates in [Chapter 4](04-combinational.md)).
- **Capacitive coupling** from neighbouring wires (crosstalk), which can flip a weakly held node.
- **Clock feedthrough and charge injection** from the switching pass transistor itself.
- **Testability**: dynamic registers forbid stopping the clock for debugging, which is one reason static or pseudo-static registers are preferred in many designs.

### Clock overlap and race problems

The dynamic TG register needs CLK and CLK̄. Suppose CLK̄ lags CLK, so that just after the rising edge both are high (1-1 overlap) for t_overlap. The NMOS devices of both T1 (gate CLK̄) and T2 (gate CLK) conduct, and a new D can run through T1, I1 and T2 to Y within the overlap. No race occurs as long as

```text
t_overlap < t_pd,tx(T1) + t_pd,inv(I1) + t_pd,tx(T2)
```

With t_pd,tx = 25 ps and t_pd,inv = 30 ps, the overlap must stay below 80 ps. A 0-0 overlap opens the PMOS devices of both TGs similarly. Since clock skew between the two lines is hard to control across a chip, relying on overlaps being short is risky.

### Two-phase non-overlapping clocks

The classic solution (inherited from NMOS design) replaces CLK/CLK̄ by two clocks φ1 and φ2 that are **never high at the same time**, separated by non-overlap gaps t_no. Each latch of a register uses one phase; for CMOS TGs both polarities are distributed (φ1, φ̄1, φ2, φ̄2), making four clock wires.

```text
φ1:  ‾‾‾‾‾‾\____________________/‾‾‾‾‾‾\____
φ2:  __________/‾‾‾‾‾‾‾‾‾‾‾‾\__________________
            |gap|          |gap|
```

**Generation.** A common generator uses two cross-coupled NOR gates: φ1 = NOR(CLK, delayed φ2) and φ2 = NOR(CLK̄, delayed φ1). One phase can rise only after the other has fallen and propagated through the delay, so the gap is set by the NOR and delay-element delays.

**Trade-offs.** The gap must exceed the worst-case skew between the phases at any register, so it guarantees freedom from race-through. But it is dead time in every cycle; during the gaps all dynamic nodes float, so a long gap worsens leakage and coupling; and routing two (or four) clock wires costs area and clock power. As clock rates rose this overhead became unacceptable, motivating single-clock styles.

### True single-phase clock (TSPC) registers

TSPC logic builds latches that need **only one clock signal, never its complement**, so there is no CLK/CLK̄ skew or overlap at all. One common form uses two cascaded clocked stages per latch:

```text
Positive latch (transparent when CLK = 1):
  stage 1: V_DD – PMOS(In) – node X – NMOS(CLK) – NMOS(In) – GND
  stage 2: V_DD – PMOS(X)  – node Q – NMOS(CLK) – NMOS(X)  – GND
Negative latch (transparent when CLK = 0): the dual
  stage 1: V_DD – PMOS(In) – PMOS(CLK) – node X – NMOS(In) – GND
  stage 2: V_DD – PMOS(X)  – PMOS(CLK) – node Q – NMOS(X)  – GND
```

**How the positive latch holds** (CLK = 0): stage 1 can only pull X up (when In = 0), and stage 2 can only pull Q up, which requires X = 0. If X rises during the hold phase, stage 2's pull-up turns off and Q floats at its old value; if X stays put, Q is unchanged. So Q cannot change while CLK = 0 (the same argument, dualised, holds for the negative latch while CLK = 1). When CLK = 1 both stages are inverters and Q = In.

A **TSPC positive-edge register** is a negative latch followed by a positive latch, all on one clock. A switch-level simulation of that cascade over 400 random clock/data steps (written for these notes) reproduced a positive-edge D register exactly. Simplified "split-output" versions with fewer transistors also exist.

**Pros:** single clock wire (lower clock load and skew problems), high speed, logic can be merged into the first stage of a latch. **Cons:** dynamic storage (minimum frequency, noise sensitivity); clock edges must be sharp, because during a slow edge a stage's clocked device is half on and glitches can propagate; series stacks of three transistors in some stages; more careful sizing than a static register.

## Pipelines and edge conventions

### Pipelining and its timing equations

Pipelining inserts registers into a long combinational path so that several data items are in flight at once. For a logic depth t_logic split into N balanced stages:

```text
Unpipelined:  T_1 = t_c-q + t_logic + t_su
N stages:     T_N = t_c-q + t_logic/N + t_su      throughput = 1/T_N
Latency:      N·T_N   (increases)
```

The register overhead t_c-q + t_su does not shrink, so the speed-up saturates.

**Worked example 5 (pipelining).** t_logic = 3.0 ns, t_c-q = 0.15 ns, t_su = 0.10 ns.

| N | T_N (ns) | f (MHz) | latency (ns) | speed-up |
|---|---|---|---|---|
| 1 | 3.25 | 308 | 3.25 | 1.00 |
| 2 | 1.75 | 571 | 3.50 | 1.86 |
| 4 | 1.00 | 1000 | 4.00 | 3.25 |
| 8 | 0.625 | 1600 | 5.00 | 5.20 |

Check: at N = 8 the overhead (0.25 ns) is 40 % of the cycle, so doubling N again would give only 0.4375 ns (1.43× more). If the 3.0 ns cannot be split evenly, the slowest stage sets the clock: stages of 1.4, 1.0 and 0.6 ns give T = 1.4 + 0.25 = 1.65 ns (606 MHz), worse than a balanced 3-stage split (1.25 ns).

### Clock skew in the setup and hold constraints

Define the **skew** δ = (arrival time of the clock at the receiving register) − (arrival at the launching register). Positive skew means the receiving clock is later (clock routed in the same direction as the data).

```text
Setup:  T + δ ≥ t_c-q + t_logic + t_su        ⇒  T ≥ t_c-q + t_logic + t_su − δ
Hold:   t_c-q,cd + t_logic,cd ≥ t_hold + δ
```

Positive skew helps setup (the receiver waits longer) but hurts hold (the receiver's edge comes late, so new data from the same edge may overwrite the value being captured). Negative skew does the reverse. Because the sign of the skew can vary from path to path (and loops exist), a designer usually budgets |δ| against both constraints.

**Worked example 6 (skew).** t_c-q = 0.15 ns, t_logic = 0.75 ns, t_su = 0.10 ns; contamination values t_c-q,cd = 0.12 ns, t_logic,cd = 0.05 ns, t_hold = 0.05 ns.

```text
Setup:  δ = +0.1 ns ⇒ T ≥ 0.15 + 0.75 + 0.10 − 0.1 = 0.90 ns
        δ = −0.1 ns ⇒ T ≥ 1.10 ns
Hold:   0.12 + 0.05 ≥ 0.05 + δ ⇒ δ ≤ 0.12 ns
```

Check: with δ = +0.1 ns the hold condition holds with only 0.02 ns to spare; with δ = +0.15 ns it fails at every clock frequency, and the fix is to add delay to the short path (or reduce the skew). Skew and jitter budgeting and clock distribution are developed in [Chapter 9](09-timing.md).

### Latch-based pipelines and time borrowing

In a two-phase latch pipeline, latches L1 (transparent on one phase) and L2 (transparent on the other) alternate along the path. Because a latch is transparent for half a cycle, a slow stage may finish late and **borrow** time from the next stage, as long as the data arrive before the next latch closes (minus its setup time). For a full cycle with two latches the condition is

```text
t_logic,A + t_logic,B + 2·t_d-q ≤ T      (each arrival also ≤ closing edge − t_su)
```

**Example.** T = 2.0 ns, t_d-q = 0.1 ns, stage A = 1.3 ns, stage B = 0.5 ns. Data leave L1 at 0.1 ns, arrive at L2 at 1.4 ns, which is 0.4 ns after L2 opened at 1.0 ns (0.4 ns borrowed, but still before L2 closes at 2.0 ns). They leave L2 at 1.5 ns and reach L1 at 2.0 ns, exactly as L1 opens for the next cycle. With edge-triggered registers at every half cycle, stage A (1.3 ns > 1.0 ns) would fail. The cost: the hold constraint is harder (latches are transparent for longer) and timing analysis must follow paths through transparent latches.

### NORA-CMOS (NO RAce dynamic pipelines)

NORA combines np-CMOS dynamic logic ([Chapter 4](04-combinational.md)) with C²MOS latches into a pipeline that is free of races under clock overlap.

- An **n-block** is dynamic logic with NMOS evaluation that precharges high; a **p-block** has PMOS evaluation and pre-discharges low. An n-block clocked by CLK (precharge when CLK = 0, evaluate when CLK = 1) can drive a p-block clocked by CLK̄ directly, because during evaluation the n-block output can only fall, which is exactly the kind of input transition a p-block can accept. Consecutive blocks of the same type are joined through a static inverter, domino-style.
- A **CLK-section** contains n-blocks clocked by CLK and p-blocks clocked by CLK̄; all of them evaluate while CLK = 1. It ends in a C²MOS latch clocked so that it is transparent while CLK = 1 and holds while CLK = 0 (the precharge phase), so the precharge values never reach the next section.
- A **CLK̄-section** is the mirror image: it evaluates while CLK = 0 and ends in a C²MOS latch transparent while CLK = 0.
- A pipeline alternates CLK-sections and CLK̄-sections, so each half cycle performs useful evaluation while the other section precharges; a CLK-section plus a CLK̄-section forms the equivalent of one register stage.
- Race-freedom under clock overlap rests on the same argument as the C²MOS pipeline: the logic between latches must not present the latch with the transition it could capture during an overlap. The usually stated condition is the non-inverting (even number of static inversions) rule above, with the dynamic blocks' monotonic outputs helping, because during evaluation a block's output can move in only one direction.

NORA's strengths are speed and density (dynamic logic, few latch transistors); its weaknesses are those of all dynamic logic: noise sensitivity, charge sharing and leakage at the precharged nodes, the need for sharp clocks, and slow p-blocks.

## Alternative sequencing

Pulse-controlled designs, special registers, and different clock arrangements can lower overhead but impose minimum-pulse and hold requirements. Use only when verification and clocking infrastructure can support the assumptions.

### Pulsed latches (pulse-triggered latches)

A **pulsed latch** is a single latch made transparent only for a short pulse of width t_pw generated at each clock edge (for example, the AND of CLK and an inverted, delayed copy of CLK, where the delay chain sets t_pw). It behaves almost like an edge-triggered register with one latch instead of two.

```text
Setup:  data may arrive up to t_su before the pulse ENDS, i.e. effective setup = t_su − t_pw (often negative)
Cycle:  T ≥ t_d-q + t_logic        (data passing a transparent latch: overhead one latch delay)
Hold:   t_c-q,cd + t_logic,cd ≥ t_hold + t_pw       (the latch stays open for t_pw after the edge)
```

**Worked example 7.** t_pw = 0.10 ns, t_d-q = 0.12 ns, t_c-q,cd = 0.08 ns, t_hold = 0.02 ns, versus a flip-flop with t_c-q + t_su = 0.25 ns. The pulsed latch overhead is 0.12 ns per cycle instead of 0.25 ns, and it can absorb a little skew and borrow up to t_pw. The price: every short path needs t_logic,cd ≥ 0.02 + 0.10 − 0.08 = 0.04 ns, the pulse generator must produce a reliable minimum width across corners (too narrow: the latch fails to write; too wide: hold violations), and pulse generators add clock power.

### Other approaches (companion material)

- **Sense-amplifier-based registers** use a precharged regenerative sense amplifier as the master stage, sampling a differential input at the clock edge; they are fast and accept small input swings.
- **Self-timed and asynchronous** design replaces the global clock by local handshakes (request/acknowledge, Muller C-elements); see [Chapter 9](09-timing.md).
- **Clock gating** and **enable registers** (a multiplexer feeding Q back to D, or a gated clock) are standard ways to hold state without a stopped clock; gated clocks must be glitch-free.

## Non-bistable sequential circuits

Not every regenerative circuit is bistable. Changing the feedback gives circuits with hysteresis (Schmitt trigger), one stable state (monostable) or none (astable).

### The Schmitt trigger

A **Schmitt trigger** is a gate whose switching threshold depends on the direction of the input: V_M+ for a rising input is higher than V_M− for a falling input. The difference V_H = V_M+ − V_M− is the **hysteresis**. It turns a slow or noisy input into clean output edges (any noise smaller than V_H cannot cause repeated switching) and is the heart of relaxation oscillators.

**CMOS 6-transistor Schmitt trigger.**

```text
Pull-down: M1 (NMOS, gate IN) from node X to GND; M2 (NMOS, gate IN) from OUT to X
           M3 (NMOS, gate OUT) from V_DD to X          (feedback)
Pull-up:   M4 (PMOS, gate IN) from V_DD to node Y; M5 (PMOS, gate IN) from Y to OUT
           M6 (PMOS, gate OUT) from Y to GND           (feedback)
```

**Rising threshold (derivation).** Start with IN = 0, OUT = V_DD. M3 is on (gate at V_DD) and holds X high. As IN rises, M1 turns on and pulls X down against M3. M2 (gate IN, source X) cannot conduct until IN exceeds V_X + V_Tn. The moment it does, OUT starts to fall, M3 weakens, X falls further, and the regenerative loop flips the output. So V_M+ is reached when M1 and M3 carry equal current with V_X = V_IN − V_Tn:

```text
M1 (saturated, at the edge):  (k1/2)(V_IN − V_Tn)²
M3 (V_GS = V_DS = V_DD − V_X, saturated): (k3/2)(V_DD − V_X − V_Tn)² = (k3/2)(V_DD − V_IN)²
Equate, with r = √(k1/k3):  r(V_IN − V_Tn) = V_DD − V_IN
⇒  V_M+ = (V_DD + r·V_Tn)/(1 + r)
By symmetry, with r_p = √(k4/k6):  V_M− = r_p·(V_DD − |V_Tp|)/(1 + r_p)
```

A stronger feedback device (k3 larger, r smaller) raises V_M+ toward V_DD; a stronger M6 lowers V_M−. (Body effect on M3 and M6 is neglected.)

**Worked example 8 (hysteresis).** V_DD = 2.5 V, V_Tn = |V_Tp| = 0.5 V.

```text
r = r_p = 1:    V_M+ = (2.5 + 0.5)/2 = 1.50 V    V_M− = 1 × 2.0/2 = 1.00 V    V_H = 0.50 V
r = r_p = 0.5:  V_M+ = (2.5 + 0.25)/1.5 = 1.83 V V_M− = 0.5 × 2.0/1.5 = 0.67 V V_H = 1.17 V
```

Check: a numerical DC sweep of the full six-transistor circuit in the square-law model (up and down, written for these notes) switches at 1.59 V / 0.91 V for r = 1 and 1.88 V / 0.62 V for r = 0.5. The hand formula marks the *onset* of regeneration, so it slightly underestimates the hysteresis; the trend and magnitude agree. Note also that if the feedback devices are too weak the formula gives V_M+ < V_M−, i.e. no hysteresis: for this symmetric case that happens when r > V_DD/(V_DD − 2V_T) = 1.67.

Other Schmitt circuits use an inverter with a weak feedback inverter (ratioed) or resistive feedback around a non-inverting buffer; the analysis idea (threshold shifted by feedback from the output) is the same.

### Monostable circuits (one-shots)

A **monostable** has one stable state; a trigger moves it to a temporary state for a fixed time, after which it returns. Its use is to produce a pulse of known width from an edge, for example the address-transition detection pulses that start a memory read ([Chapter 10](10-memory.md)) or the pulse generator of a pulsed latch.

- **Delay-line version:** Y = X·(delayed, inverted X). After a rising edge of X both inputs of the AND are high until the inverted copy arrives, so the pulse width equals the delay of the inverting chain (e.g. 3 inverters × 40 ps = 120 ps). Using XOR instead gives a pulse on both edges.
- **RC version:** an edge charges or discharges an RC node, and the pulse lasts until the node crosses the switching threshold V_M of the next gate: t_pulse = RC·ln[V_DD/(V_DD − V_M)], which is 0.69·RC for V_M = V_DD/2 (e.g. R = 10 kΩ, C = 1 pF gives 6.9 ns). The width depends on V_M, so a Schmitt-trigger input makes it more predictable.

### Astable circuits: ring and relaxation oscillators

An **astable** circuit has no stable state and oscillates.

**Ring oscillator.** An odd number N of inverters in a loop has no consistent static state, so a transition circulates forever. One period requires the transition to travel round the ring twice (once as a rising and once as a falling edge at each node):

```text
T = 2·N·t_p = N·(t_pHL + t_pLH)
```

For N = 5 and t_p = 50 ps, T = 500 ps and f = 2 GHz; with t_pHL = 40 ps and t_pLH = 60 ps the period is still 5 × 100 = 500 ps. Ring oscillators are the standard way to measure gate delay on a new process. Starving the inverters' current with a control voltage makes a voltage-controlled oscillator (used in PLLs, [Chapter 9](09-timing.md)).

**Relaxation oscillator.** A Schmitt-trigger inverter whose output charges a capacitor through a resistor, with the capacitor driving the Schmitt input. The capacitor swings between V_M− and V_M+, charging toward V_DD and discharging toward 0:

```text
t_charge    = RC·ln[(V_DD − V_M−)/(V_DD − V_M+)]
t_discharge = RC·ln[V_M+/V_M−]
T = t_charge + t_discharge
```

With V_M+ = 1.5 V, V_M− = 1.0 V, V_DD = 2.5 V: t_charge = RC·ln(1.5/1.0) = 0.405·RC and t_discharge = RC·ln(1.5/1.0) = 0.405·RC, so T = 0.811·RC; for R = 10 kΩ and C = 1 pF, T = 8.11 ns (123 MHz). Hysteresis is essential here: without it the circuit would settle at V_M.

## Common mistakes / exam traps

- **Latch versus register.** A positive latch passes D to Q during the whole high phase; a positive-edge register copies D only at the rising edge. Drawing latch behaviour for a register (or the reverse) is the most common waveform error.
- **Fixing hold violations with a slower clock.** The hold condition has no T in it. Add short-path delay or reduce skew.
- **Sign of the skew.** Positive skew (receiver later) relaxes setup and tightens hold. Write δ into both inequalities with the right sign and say which register is the receiver.
- **Setup time of the TG register.** It includes the feedback inverter: t_su = 3·t_inv + t_tx, not just the input path; t_c-q is t_tx + t_inv because the master output is already valid.
- **Forgetting that SR flip-flops and NMOS-feedback latches are ratioed.** The write path must pull the node past V_M of the opposite inverter; size accordingly.
- **Thinking C²MOS needs non-overlapping clocks.** It tolerates overlap; it needs fast clock edges. And in a pipeline it is race-free only with non-inverting logic between registers.
- **Treating dynamic registers as static.** They need a minimum clock frequency; clock feedthrough and charge sharing reduce the stored level.
- **Calling the metastable point stable.** At C the loop gain exceeds 1; a stable point needs loop gain below 1.
- **Believing metastability can be eliminated.** It can only be made improbable; MTBF grows exponentially with the resolution time allowed.
- **Pipelining arithmetic.** Overhead t_c-q + t_su is paid in every stage; the clock is set by the slowest stage, and latency grows.
- **Ring-oscillator period.** T = 2·N·t_p, not N·t_p; N must be odd.
- **Schmitt trigger formula direction.** A stronger feedback transistor widens the hysteresis (raises V_M+, lowers V_M−).

## Summary / cheat sheet

```text
Static vs dynamic   feedback (any f) vs stored charge (needs f_min, noise-sensitive)
Latch / register    positive latch transparent at CLK=1; register = negative latch + positive latch
Register timing     T ≥ t_c-q + t_logic + t_su − δ ;  t_c-q,cd + t_logic,cd ≥ t_hold + δ
Bistability         stable where loop gain < 1 ; metastable point C has |A|² > 1
Regeneration        τ = R_o·C/(A−1) ≈ C/g_m ; t_resolve = τ·ln(ΔV_f/ΔV_0)
MTBF                e^{t_r/τ}/(T_0·f_clk·f_data)
SR latch (NOR)      S=R=1 forbidden; CMOS clocked SR is ratioed: pull node below V_M
TG master–slave     t_su = 3t_inv + t_tx ; t_c-q = t_tx + t_inv ; t_hold ≈ 0 (ideal clocks)
Dynamic TG reg.     t_su ≈ t_tx ; t_c-q = t_tx + t_inv ; f_min from C·ΔV/I_leak ;
                    feedthrough ΔV = V_clk·C_c/(C_c + C)
Overlap race        TG register: t_overlap < t_tx + t_inv + t_tx
Two-phase clocks    φ1·φ2 = 0 always ; gap > skew ; costs dead time + 4 clock lines
C²MOS               overlap-insensitive if clock edges sharp; pipeline needs non-inverting logic
TSPC                one clock only; dynamic; needs sharp edges
Pipelining          T_N = t_c-q + t_logic/N + t_su ; latency N·T_N
Latch borrowing     t_A + t_B + 2t_d-q ≤ T
Pulsed latch        overhead t_d-q ; hold: t_c-q,cd + t_logic,cd ≥ t_hold + t_pw
NORA                np-CMOS blocks + C²MOS latches; CLK- and CLK̄-sections alternate
Schmitt (6T)        V_M+ = (V_DD + rV_Tn)/(1+r), r = √(k1/k3) ; V_M− = r_p(V_DD − |V_Tp|)/(1+r_p)
Monostable          width = delay of inverting chain, or RC·ln[V_DD/(V_DD − V_M)]
Ring oscillator     T = 2N·t_p (N odd)
Relaxation osc.     T = RC{ln[(V_DD−V_M−)/(V_DD−V_M+)] + ln[V_M+/V_M−]}
```

## Check yourself

Does increasing clock period always fix bad data capture? No. A hold violation may happen directly after the same active edge.

## Practice problems

**Problem 1 (latch versus register waveforms).** CLK is high during [0, 5) ns and [10, 15) ns and low during [5, 10) and [15, 20). D is 0 before 2 ns, 1 during [2, 7), 0 during [7, 12), 1 during [12, 18) and 0 after 18 ns. All elements start with Q = 0. Give Q for (a) a positive latch, (b) a negative latch, (c) a positive-edge register.

**Solution.** (a) Transparent while CLK = 1: Q = 0 on [0, 2), 1 on [2, 5); holds 1 through [5, 10) (the fall of D at 7 ns is ignored); transparent again at 10 ns with D = 0, so Q = 0 on [10, 12) and 1 on [12, 15); holds 1 through [15, 20). (b) Holds 0 on [0, 5); transparent on [5, 10): Q = 1 on [5, 7) and 0 on [7, 10); holds 0 on [10, 15); transparent on [15, 20): Q = 1 on [15, 18) and 0 on [18, 20). (c) Samples D at the rising edges, 0 ns and 10 ns, where D = 0 both times: Q = 0 throughout. The register ignores all three D pulses because none of them covers a rising edge.

**Problem 2 (regeneration).** A cross-coupled pair has C = 20 fF per node, g_m = 1 mS and R_o = 30 kΩ. Find τ and the time to go from a 5 mV imbalance to 1.65 V.

**Solution.** A = g_m·R_o = 30. τ = R_o·C/(A − 1) = (30 kΩ × 20 fF)/29 = 600 ps/29 = 20.7 ps (C/g_m = 20 ps). t = τ·ln(1.65/0.005) = 20.7 ps × ln 330 = 20.7 × 5.80 = 120 ps.

**Problem 3 (SR flip-flop sizing).** In the clocked CMOS SR flip-flop of worked example 2, the holding PMOS has (W/L)_p = 3. What minimum (W/L) does each of the two series NMOS need to pull Q̄ to V_M = 1.25 V? What if a single NMOS (no clock gating) did the job?

**Solution.** Both devices are in the linear region with the same overdrive (2.0 V) and |V_DS| (1.25 V), so the condition is k'_n·(W/L)_n,eq = k'_p·(W/L)_p ⇒ (W/L)_n,eq = 0.4 × 3 = 1.2. Two equal series devices act as one of (W/L)/2, so each needs (W/L) ≥ 2.4. A single NMOS would need only (W/L) ≥ 1.2: the clock gating doubles the pull-down area, one reason clocked SR flip-flops are bulky.

**Problem 4 (TG register timing).** For the static TG master–slave register of this chapter, t_pd,inv = 40 ps and t_pd,tx = 20 ps. (a) Find t_su, t_c-q and the register overhead per cycle. (b) In the dynamic TG register built from the same devices, what clock overlap can be tolerated? (c) In a pipeline with t_logic = 600 ps and no skew, what is the maximum clock frequency with the static register?

**Solution.** (a) t_su = 3 × 40 + 20 = 140 ps; t_c-q = 20 + 40 = 60 ps; overhead 200 ps. (b) t_overlap < t_tx + t_inv + t_tx = 20 + 40 + 20 = 80 ps. (c) T ≥ 60 + 600 + 140 = 800 ps ⇒ f_max = 1.25 GHz.

**Problem 5 (pipeline depth with skew).** A 4.8 ns combinational function can be cut into any number of equal stages. Registers have t_c-q = 0.20 ns and t_su = 0.15 ns, and the worst-case skew is δ = −0.10 ns (receiver early). How many stages are needed for 1 GHz, and what is the latency?

**Solution.** Setup: T ≥ t_c-q + t_logic/N + t_su − δ = 0.20 + 4.8/N + 0.15 + 0.10. For T = 1.0 ns: 4.8/N ≤ 0.55 ⇒ N ≥ 8.73 ⇒ N = 9 stages (stage logic 0.533 ns, T_min = 0.983 ns). Latency = 9 × 1.0 ns = 9.0 ns, compared with 0.20 + 4.8 + 0.15 + 0.10 = 5.25 ns unpipelined: throughput rises 5.25×, latency rises 1.7×.

**Problem 6 (hold with skew).** Registers have t_c-q,cd = 0.10 ns and t_hold = 0.08 ns. The clock arrives at the receiving register 0.15 ns after the launching register. Which logic paths fail, and does lowering the clock frequency help?

**Solution.** Hold: 0.10 + t_logic,cd ≥ 0.08 + 0.15 ⇒ t_logic,cd ≥ 0.13 ns. Any path whose fastest route is shorter than 0.13 ns (for example a direct register-to-register connection or a single gate of 0.05 ns) fails. Lowering the frequency does not help because T does not appear in the hold condition; insert delay (buffers) in the short paths or reduce the skew.

**Problem 7 (Schmitt trigger).** A 6-transistor CMOS Schmitt trigger runs at V_DD = 3.3 V with V_Tn = |V_Tp| = 0.6 V and r = r_p = 0.7. Compute V_M+, V_M− and the hysteresis. What r gives no hysteresis at all?

**Solution.** V_M+ = (3.3 + 0.7 × 0.6)/1.7 = 3.72/1.7 = 2.19 V. V_M− = 0.7 × (3.3 − 0.6)/1.7 = 1.89/1.7 = 1.11 V. V_H = 1.08 V. Hysteresis vanishes when V_M+ = V_M−: (V_DD + rV_T) = r(V_DD − V_T) ⇒ r = V_DD/(V_DD − 2V_T) = 3.3/2.1 = 1.57. Feedback transistors must be strong enough (r below about 1.57) for the circuit to show hysteresis.

**Problem 8 (oscillators).** (a) An 11-stage ring oscillator oscillates at 250 MHz. What is the average inverter delay? (b) A relaxation oscillator uses a Schmitt inverter with V_M+ = 2.0 V and V_M− = 1.0 V at V_DD = 3.0 V, R = 20 kΩ and C = 2 pF. Find the period and the duty cycle.

**Solution.** (a) T = 2N·t_p ⇒ t_p = 1/(2 × 11 × 250 MHz) = 4 ns/22 = 182 ps. (b) RC = 40 ns. t_charge = 40 ns × ln[(3 − 1)/(3 − 2)] = 40 × ln 2 = 27.7 ns. t_discharge = 40 ns × ln(2.0/1.0) = 27.7 ns. T = 55.5 ns (18.0 MHz); the duty cycle is 50 % because the thresholds are placed symmetrically about V_DD/2.

**Problem 9 (C²MOS pipeline rule).** A designer places a single static inverter between two C²MOS registers. Explain, using the 1-1 clock overlap, why this can fail, and give two fixes.

**Solution.** During a 1-1 overlap (CLK and CLK̄ both high) every C²MOS stage can only pull down. The launching register's slave may therefore pull its Q from 1 to 0. The inverter turns that into a 0 → 1 transition at the next register's D. The next register's master can respond to a rising D (it pulls its output down, which is allowed during 1-1 overlap), so it captures data launched by the same clock edge: a race. Fixes: make the logic non-inverting (move the inversion elsewhere or add a second inverter so the number of inversions is even), or use clocks without overlap (or with overlap shorter than the race path), at the cost of the C²MOS advantage.

**Problem 10 (dynamic register limits).** A dynamic register's storage node has C = 8 fF, leakage 40 pA, and coupling C_c = 0.6 fF to a 2.5 V clock line. The following inverter tolerates a total disturbance of 0.6 V. What is the lowest clock frequency?

**Solution.** Feedthrough ΔV = 2.5 × 0.6/(0.6 + 8) = 0.174 V. That leaves 0.6 − 0.174 = 0.426 V for leakage droop. t = C·ΔV/I = 8 fF × 0.426 V / 40 pA = 85 µs. The node floats for half a period, so T/2 ≤ 85 µs ⇒ T ≤ 170 µs ⇒ f ≥ 5.9 kHz.

## Paired lab

Trace a master–slave register through both clock levels. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/06-sequential.py)
- [Rust](../examples/rust/06-sequential.rs)
