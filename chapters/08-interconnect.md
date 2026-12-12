# 8. Coping with Interconnect

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Compute wire resistance from sheet resistance and geometry, wire capacitance from parallel-plate and fringing models, and estimate wire inductance, characteristic impedance and time of flight.
- Choose between lumped C, lumped RC, distributed RC and transmission-line models, derive the 0.38·RC delay of a distributed line and its Elmore value RC/2, and compute Elmore delays of RC trees.
- Estimate crosstalk on floating and driven victims, check a wire against electromigration limits, and compute IR drop and L·di/dt ground bounce.
- Derive the optimal number and size of repeaters on a long wire and the optimal stage ratio of a tapered buffer (e without self-loading, about 3.6 with it), and apply them numerically.
- Explain low-swing signalling, the elements of an I/O pad ring and the role of the package.

## Electrical parameters

A wire is not an ideal equipotential. It has series **resistance**, **capacitance** to the substrate and to neighbouring wires, and (for wide, long wires and especially in the package) **inductance**. Which of these matters depends on the wire's length and on the signal's *edge rate*, not on the clock frequency alone.

### Resistance and sheet resistance

For a uniform conductor of resistivity ρ, length L, width W and thickness H,

```text
R = ρ·L/(H·W) = R_□·(L/W),      R_□ = ρ/H   (ohms per square)
```

Since the thickness of a layer is fixed by the process, designers work with the **sheet resistance** R_□ and count **squares** (L/W). A 1 μm × 1 μm square and a 100 μm × 100 μm square of the same layer have the same resistance.

Typical orders of magnitude for a mid-1990s process (they vary between processes):

| Layer | R_□ (Ω/□) |
|---|---|
| Aluminium (0.5–1 μm thick, ρ ≈ 2.7 μΩ·cm) | 0.03–0.07 |
| Polysilicon, plain | 20–40 |
| Polysilicon, silicided | 2–4 |
| n⁺/p⁺ diffusion, plain | 20–150 |
| n⁺/p⁺ diffusion, silicided | 2–4 |
| n-well | ~1000 |

Contacts and vias add a few ohms (or more) each; using several in parallel reduces this and improves reliability. At very high frequency the current crowds into a skin of depth δ = √(ρ/(π·f·μ)); for aluminium δ ≈ 8 μm at 100 MHz and 2.6 μm at 1 GHz, so the skin effect was negligible for on-chip wires of the period but matters for wide power and clock lines at high frequency.

**Worked example 1: wire resistance.**

```text
Al, 0.6 μm thick:  R_□ = 2.7e-8 Ω·m / 0.6e-6 m = 0.045 Ω/□
1 mm long, 1 μm wide:   1000 squares × 0.045 = 45 Ω
same route in plain poly (30 Ω/□), 100 μm long, 1 μm wide:  100 × 30 = 3 kΩ
```

Check: 45 Ω is small next to a minimum transistor's equivalent resistance (about 10 kΩ), but 3 kΩ of poly in only 100 μm is comparable to a transistor: never route long signals in poly or diffusion.

### Capacitance: parallel plate and fringing

A wire of width W over a ground plane (the substrate or a lower layer) at dielectric distance t_di has an area (parallel-plate) component

```text
C_pp = ε_di·W·L / t_di,     ε_ox = 3.9 × 8.854e-12 F/m = 0.0345 fF/μm
```

so with t_di = 1 μm, C_pp = 0.0345 fF per μm² of wire. Because real wires have thickness comparable to their width, field lines also leave the **sidewalls** and the top edges and terminate on the ground plane: the **fringing** capacitance. It is roughly independent of W, so it dominates for narrow wires, which is why wire capacitance per unit length does not fall in proportion to width.

A convenient empirical model (companion material: the Sakurai–Tamaru fit for a single line of width W and thickness T at height H above a plane) is

```text
C/(ε·L) ≈ 1.15·(W/H) + 2.80·(T/H)^0.222
```

**Worked example 2: wire capacitance.** W = 1 μm, T = 0.6 μm, H = 1 μm, oxide.

```text
1.15·1 + 2.80·0.6^0.222 = 1.15 + 2.80·0.893 = 3.65
C/L = 3.65 × 0.0345 fF/μm ≈ 0.126 fF/μm      (pure parallel plate: 0.0345 fF/μm)
fringing share = 2.50/3.65 ≈ 68 %
```

For W = 10 μm the same model gives 0.48 fF/μm with only 18 % fringing; for W = 0.5 μm, 0.106 fF/μm with 81 % fringing. The rule of thumb "about 0.1–0.2 fF per μm for a minimum-width wire" follows. A 1 mm minimum wire therefore loads its driver with roughly 0.13 pF, equivalent to dozens of gate inputs.

**Interwire capacitance.** Wires on the same layer at spacing s couple through their sidewalls, and wires on layers above and below add further coupling. As spacing shrinks, an increasing fraction of a wire's total capacitance is to its *neighbours* rather than to ground. That fraction cannot be treated as a fixed load: its effect depends on what the neighbours do (see crosstalk below).

### Inductance

Any current loop has inductance, so a wire's inductance depends on where its **return current** flows, which on a chip is often poorly defined. For a line over a nearby ground return in a homogeneous dielectric, capacitance and inductance per unit length are linked by

```text
c·l = ε·μ = ε_r / c₀²       (c₀ = 3.0e8 m/s)
v   = 1/√(l·c) = c₀/√ε_r = 15 cm/ns in SiO₂ (ε_r = 3.9)
Z₀  = √(l/c)
```

From worked example 2, c = 0.126 fF/μm = 0.126 pF/mm, so l = 3.9/((3.0e8)²·1.26e-10 F/m) ≈ 0.34 nH/mm and Z₀ ≈ √(0.34e-9/0.126e-12) ≈ 52 Ω. (This is an estimate: it assumes a homogeneous dielectric and a well-defined return directly under the wire.) Bond wires have roughly 1 nH per mm and package pins several nH, so inductance is first a **package** problem (ground bounce), and only for long, wide, low-resistance on-chip lines with fast edges a signal-integrity problem.

## Distributed delay

### Lumped capacitance model

When the wire resistance is small compared with the driver's, the wire is just a capacitor added to the load:

```text
t_p = 0.69·R_driver·(C_wire + C_load)
```

This is the default for short wires and is what chapter 3's inverter delay formula already assumes.

### Lumped RC model

Lumping the whole wire into one resistor R_w = r·L feeding one capacitor C_w = c·L gives t_p = 0.69·R_w·C_w and a 10–90 % rise time of 2.2·R_w·C_w. It is pessimistic for a real wire because it pretends all the capacitance sits at the far end, behind all the resistance.

### Distributed RC line and the 0.38·RC result

Split the wire into N segments of resistance r·ΔL and capacitance c·ΔL. In the limit ΔL → 0, Kirchhoff's laws give the **diffusion equation**

```text
r·c · ∂V/∂t = ∂²V/∂x²
```

so a step at the near end spreads along the wire like heat along a rod; the delay to a point at distance x scales as r·c·x², i.e. **quadratically with length**.

*Elmore estimate.* For the N-segment ladder (each segment R/N followed by C/N, R = r·L, C = c·L), the capacitance at node k sees k·R/N of resistance shared with the path to the far end, so

```text
τ_far = ∑_{k=1}^{N} (C/N)·(k·R/N) = R·C·(N + 1)/(2N)  →  R·C/2   as N → ∞
```

Half of the lumped value, because on average the capacitance sits halfway along the resistance.

*Exact 50 % point.* The distributed line's step response is not a single exponential, so the 50 % delay is not 0.69·τ. Solving the diffusion equation (or simulating a fine ladder) gives

```text
t_50% ≈ 0.38·R·C       t_10–90% ≈ 0.9·R·C       (lumped RC: 0.69·RC and 2.2·RC)
```

Ladder simulation in a scratch script (step input, open far end, R = C = 1):

| Segments N | t_50 % / RC | t_10–90 % / RC | Elmore τ / RC |
|---|---|---|---|
| 1 | 0.693 | 2.20 | 1.00 |
| 2 | 0.556 | 1.46 | 0.75 |
| 10 | 0.416 | 1.00 | 0.55 |
| 100 | 0.383 | 0.91 | 0.505 |
| 400 | 0.380 | 0.90 | 0.50 |

So 0.69·(RC/2) = 0.345·RC slightly underestimates the true 0.38·RC, while the Elmore value itself (0.5·RC) overestimates it. About ten segments are already within 10 %.

*With a driver and a load.* A good closed-form estimate for a driver of resistance R_s driving a distributed wire (R_w, C_w) terminated by C_L is

```text
t_p ≈ 0.69·R_s·(C_w + C_L) + 0.38·R_w·C_w + 0.69·R_w·C_L
```

The scratch simulation agreed with it to within about 3 % for several R_s and C_L values (e.g. R_s = R_w, C_L = C_w: simulated 2.51·R_wC_w, formula 2.45·R_wC_w).

*When does wire RC matter?* Setting the wire term equal to a gate delay t_gate gives a critical length L_crit = √(t_gate/(0.38·r·c)). With r = 0.1 Ω/μm, c = 0.15 fF/μm and t_gate = 100 ps, L_crit ≈ 4.2 mm: in a 1996 process, only long global wires were RC-limited, but the quadratic dependence makes every doubling of length four times worse.

### Elmore delay of RC trees

For an RC tree (a network of resistors with no loops, capacitors from every node to ground, driven by a step at the root), the Elmore delay to node i is

```text
τ_i = ∑_k C_k · R_ik
```

where R_ik is the resistance of the portion of the path from the source to node i that is **shared** with the path from the source to node k. Capacitors on the path to i are weighted by their full path resistance; capacitors on side branches are weighted only by the resistance up to the branching point. The 50 % delay is estimated as 0.69·τ_i (good for a dominant pole, slightly pessimistic or optimistic otherwise).

**Worked example 3: Elmore delay of a tree.** Source → R1 = 100 Ω → node 1 (C1 = 10 fF). From node 1, branch A: R2 = 200 Ω → node 2 (20 fF) → R3 = 300 Ω → node 3 (30 fF). Branch B: R4 = 400 Ω → node 4 (10 fF) → R5 = 100 Ω → node 5 (40 fF).

```text
Delay to node 3 (path R1, R2, R3 = 600 Ω):
  C1: shared R1           = 100 Ω × 10 fF =  1 ps
  C2: shared R1+R2        = 300 Ω × 20 fF =  6 ps
  C3: shared R1+R2+R3     = 600 Ω × 30 fF = 18 ps
  C4: shared R1 only      = 100 Ω × 10 fF =  1 ps
  C5: shared R1 only      = 100 Ω × 40 fF =  4 ps
  τ3 = 30 ps,  t_p ≈ 0.69 × 30 = 20.7 ps

Delay to node 5 (path R1, R4, R5 = 600 Ω):
  C1: 100 × 10 = 1;  C2: 100 × 20 = 2;  C3: 100 × 30 = 3;
  C4: 500 × 10 = 5;  C5: 600 × 40 = 24      τ5 = 35 ps,  t_p ≈ 24.2 ps
```

Check: a full circuit simulation of the same tree (eigen-decomposition of the node equations in a scratch script) gave 21.3 ps and 25.4 ps, within 5 % of the Elmore estimates. Notice that node 5 is slower although both paths have 600 Ω: its big capacitor sits at the end of its path.

### Transmission-line effects

When inductance matters, a wire behaves as a transmission line: a step travels at v = 1/√(l·c) and the line looks to the driver like a resistance Z₀ = √(l/c) until reflections return. At a load Z_L the reflection coefficient is

```text
ρ = (Z_L − Z₀)/(Z_L + Z₀)       (open: +1, short: −1, matched Z_L = Z₀: 0)
```

Unterminated lines ring (overshoot and undershoot around the final value), which costs noise margin and settling time. Remedies: **series termination** at the source (R_s + R_driver = Z₀; the half-amplitude wave doubles at the open far end) or **parallel termination** at the load (Z_L = Z₀, at the cost of static current).

Rules of thumb (companion material) for when an on-chip or board line should be treated as a transmission line:

```text
1. the edge is fast compared with the flight time:   t_r < 2.5·t_flight,  t_flight = L/v
2. the line resistance is small compared with Z₀:    R_line < 5·Z₀
```

If (2) fails, the line is RC-dominated (resistance damps the wave); if (1) fails, the wire looks lumped for that edge.

**Worked example 4: is a 1 cm on-chip wire a transmission line?** t_flight = 1 cm / 15 cm/ns ≈ 66 ps, so edges faster than 2.5 × 66 ≈ 165 ps would be needed.

```text
1 μm wide:   R = 0.045 × 10 000 = 450 Ω;  Z₀ ≈ 52 Ω; 5Z₀ = 260 Ω < 450 Ω ⇒ RC line
10 μm wide:  R = 45 Ω;  c = 0.48 fF/μm ⇒ Z₀ = √3.9/(c₀·c) ≈ 14 Ω; 5Z₀ = 68 Ω > 45 Ω
             ⇒ transmission-line behaviour possible, but only for edges under ~165 ps
```

With mid-1990s on-chip edges of several hundred picoseconds, transmission-line behaviour was essentially confined to the package and the board (and wide clock trunks); on-chip wires were modelled as RC.

## Coupling and reliability

### Capacitive coupling and crosstalk

A coupling capacitance C_c between an aggressor wire and a victim wire injects charge into the victim whenever the aggressor switches.

**Floating victim** (a dynamic node, or a precharged bus line): charge is shared between C_c and the victim's capacitance to ground C_g, so

```text
ΔV_victim = ΔV_aggressor · C_c/(C_c + C_g)
```

This disturbance is permanent until the node is next driven, which is why dynamic nodes are so sensitive.

**Driven victim** (held by a gate of resistance R_v): for an aggressor ramp of amplitude ΔV and rise time t_r, the victim obeys (C_g + C_c)·dv/dt + v/R_v = C_c·ΔV/t_r during the ramp, so

```text
v(t_r) = R_v·C_c·(ΔV/t_r)·(1 − e^(−t_r/τ)),     τ = R_v·(C_g + C_c)
```

and it decays back to zero afterwards. A strong victim driver (small R_v) and slow aggressor edges keep the bump small.

**Delay impact (Miller effect).** If victim and aggressor switch at the same time in **opposite** directions, the voltage across C_c changes by 2·ΔV, so C_c counts double; switching in the **same** direction it counts zero. Delay-critical wires must be timed with the coupling multiplied by 0 to 2.

**Worked example 5: crosstalk.** Aggressor swing 5 V, C_c = 50 fF (a long parallel run), C_g = 150 fF.

```text
floating victim:                      ΔV = 5 × 50/(50 + 150) = 1.25 V   (dangerous)
driven victim, R_v = 2 kΩ, t_r = 2 ns: τ = 2 kΩ × 200 fF = 0.4 ns
   v = 2 kΩ × 50 fF × (5 V/2 ns) × (1 − e^(−5)) = 0.25 × 0.993 ≈ 0.25 V
```

Remedies: increase spacing, avoid long parallel runs (or cross wires at right angles on adjacent layers), insert **shield** wires tied to a supply between sensitive lines, keep dynamic nodes short and use keepers, and avoid very fast aggressor edges.

### Electromigration

A high DC current density in aluminium transports metal atoms with the electron flow ("electron wind"), opening voids (eventually breaking the wire) and growing hillocks or whiskers (shorting to neighbours). The mean time to failure follows Black's equation

```text
MTF = A · J^(−n) · exp(E_a/(k·T)),     n ≈ 2,  E_a ≈ 0.5–0.7 eV for Al
```

so doubling the current density cuts the lifetime by about 4, and heat accelerates failure (with E_a = 0.6 eV, a wire at 85 °C lasts about 7 times longer than at 125 °C). Designers check a **maximum current density**, typically 0.5–1 mA/μm² (0.5–1 × 10⁵ A/cm²) for aluminium. Supply lines and unidirectional DC currents are the main concern; bidirectional signal currents are much less prone. Copper-doped aluminium and, later, copper raised the limit.

**Worked example 6: electromigration check.** A supply line carries 10 mA average, the metal is 0.8 μm thick, J_max = 1 mA/μm².

```text
required cross-section ≥ 10 mA / 1 mA/μm² = 10 μm²   ⇒  W ≥ 10/0.8 = 12.5 μm
```

A minimum 1 μm line would carry 12.5 mA/μm² and fail early. Contacts and vias need the same check (use several in parallel).

### IR drop on supply lines

Supply rails have resistance, so cells far from the pad see V_DD − I·R and ground + I·R; both reduce speed and noise margin. If the rail of resistance R carries a total current I drawn **uniformly** along its length from a single feed point, the current at distance x is I·(1 − x/L), and integrating r·I·(1 − x/L) over the length gives

```text
ΔV_far end = R·I/2        (fed from one end)
ΔV_middle  = R·I/8        (fed from both ends: each half has R/2 and carries I/2, giving (R/2)(I/2)/2)
```

**Worked example 7: IR drop.** A 2 mm long, 10 μm wide Al rail (0.045 Ω/□): 200 squares, R = 9 Ω. A 20 mA block at its far end sees ΔV = 9 × 0.02 = 0.18 V on V_DD (and another 0.18 V on ground, a total noise of 0.36 V). If the same 20 mA is drawn uniformly along the rail, the far-end drop is 0.09 V; feeding from both ends cuts the worst drop to 9 × 0.02/8 ≈ 0.02 V. Remedies: wider rails, more supply pads, grid (mesh) power distribution, feeding from both ends.

### L·di/dt and ground bounce

The supply current reaches the die through bond wires and package pins with inductance L. A changing current produces a voltage across it, ΔV = L·di/dt, which lifts the on-chip ground (and lowers V_DD): **ground bounce** or simultaneous-switching noise. It is worst when many output drivers switch large off-chip loads at the same time.

To estimate di/dt, model the current pulse when a driver charges C_L by V in a transition time t_r as a triangle with peak I_p: the charge is C_L·V = I_p·t_r/2, so I_p = 2·C_L·V/t_r, and the current ramps up in t_r/2, giving di/dt ≈ 4·C_L·V/t_r².

**Worked example 8: ground bounce.** Eight output drivers each switch C_L = 50 pF through 5 V with t_r = 5 ns, sharing one ground pin of L = 5 nH.

```text
per driver: I_p = 2 × 50 pF × 5 V / 5 ns = 100 mA;  di/dt = 100 mA/2.5 ns = 40 mA/ns
total di/dt = 8 × 40 mA/ns = 0.32 A/ns
ΔV = 5 nH × 0.32 A/ns = 1.6 V        (with four ground pins in parallel: 5/4 nH ⇒ 0.4 V)
```

1.6 V of bounce on a 5 V system can flip quiet inputs and outputs. Remedies: many supply and ground pins (inductances in parallel, ignoring mutual coupling), separate supplies for I/O drivers and core, pins with short bond wires (centre of the package side), slower or current-controlled output edges, staggered switching, on-chip decoupling capacitance, and low-inductance packages.

## Engineering faster signals

### Reducing RC

- Route long signals in the **lowest-resistance** layer (upper metal), never in poly or diffusion; silicide poly where it must be used.
- **Widen** long wires: R falls as 1/W while C grows only slowly (fringing is fixed), so r·c falls; but the wider wire loads its driver more.
- Increase **spacing** to cut coupling; use thicker upper metals.
- **Shorten** wires by floorplanning: place communicating blocks next to each other. Because delay ∝ L², this is the most effective remedy of all.
- Break long wires with **repeaters** to turn quadratic delay into linear delay.

### Repeater insertion: optimal number and size

Divide a wire of length L (r, c per unit length) into N equal segments, each driven by an inverter that is s times a minimum inverter. A minimum inverter has equivalent resistance R₀, input capacitance C_g and output (self-loading) capacitance C_d. Using the driver/wire/load formula above for each segment:

```text
t_seg = 0.69·(R₀/s)·(s·C_d + c·L/N + s·C_g) + 0.38·r·c·(L/N)² + 0.69·(r·L/N)·(s·C_g)

t_total = N·t_seg
        = 0.69·N·R₀·(C_d + C_g)  +  0.69·R₀·c·L/s  +  0.38·r·c·L²/N  +  0.69·r·L·s·C_g
```

The first and third terms depend on N only, the second and fourth on s only, so the two optimizations separate:

```text
∂t/∂N = 0:  0.69·R₀·(C_d + C_g) = 0.38·r·c·L²/N²   ⇒  N_opt = L·√(0.38·r·c / (0.69·R₀·(C_d + C_g)))
∂t/∂s = 0:  0.69·R₀·c·L/s² = 0.69·r·L·C_g           ⇒  s_opt = √(R₀·c / (r·C_g))
```

Interpretation: at the optimum, the **wire delay of each segment, 0.38·r·c·(L/N)², equals the intrinsic delay of a repeater, 0.69·R₀·(C_d + C_g)**; and the repeater size balances the driver-resistance-times-wire-capacitance term against the wire-resistance-times-gate-capacitance term. Substituting back,

```text
t_min = 2·L·√(0.38·0.69·r·c·R₀·(C_d + C_g)) + 1.38·L·√(R₀·C_g·r·c)
```

which is **linear in L**: repeaters convert the quadratic wire delay into a linear one. Each term involves the product of the technology's gate time constant (R₀C) and wire time constant (r·c).

**Worked example 9: repeaters on a 20 mm bus.** r = 0.1 Ω/μm, c = 0.15 fF/μm, L = 20 mm, R₀ = 10 kΩ, C_g = C_d = 3 fF.

```text
N_opt = 20 000 μm · √(0.38 × 0.1 × 0.15e-15 / (0.69 × 10e3 × 6e-15))
      = 20 000 × √(1.377e-7) = 20 000 × 3.71e-4 = 7.4   → use 7
s_opt = √(10e3 × 0.15e-15 / (0.1 × 3e-15)) = √5000 ≈ 71

N = 7, s = 71 (terms in ps):  0.69·7·10k·6f = 290;  0.69·10k·3 pF/71 = 293;
                              0.38·0.1·0.15f·(20 000)²/7 = 326;  0.69·2 kΩ·71·3f = 293
t_total ≈ 1.20 ns            (formula t_min with N = 7.42: 1.20 ns)

Unrepeated, same size-71 driver (N = 1): 41 + 293 + 2280 + 293 = 2.91 ns
Unrepeated, minimum driver (s = 1, N = 1): ≈ 11 ns
```

Checks: the total is flat near the optimum (N = 6: 1.214 ns, 8: 1.202 ns, 9: 1.211 ns), so rounding N costs almost nothing; a brute-force search over N and s found the same optimum. Each optimal segment (20 mm/7.42 ≈ 2.7 mm) has a wire delay of 41 ps, exactly the repeater intrinsic delay 0.69·10 kΩ·6 fF = 41 ps. Repeaters cost area, power and placement constraints (they must sit in the middle of other blocks), so in practice designers often use fewer, smaller repeaters than the delay optimum.

### Driving large capacitive loads: tapered buffers

Driving a large load C_L (a pad, a clock net, a long bus) directly from a small gate of input capacitance C_in is hopelessly slow; sizing up one big driver merely moves the problem to the gate driving it. The solution is a chain of N inverters, each f times larger than the previous, so f^N = F = C_L/C_in.

Model a stage driving f times its own input capacitance as

```text
t_stage = t_unit·(γ + f)       t_unit = 0.69·R_eq·C_g,   γ = C_d/C_g (self-loading)
```

(equivalently t_p0·(1 + f/γ) with t_p0 = γ·t_unit, the unloaded delay). Total delay with N = ln F / ln f stages:

```text
t = N·t_unit·(γ + f) = t_unit·ln F · (γ + f)/ln f
d/df [(γ + f)/ln f] = 0   ⇒   ln f − (γ + f)/f = 0   ⇒   f = e^(1 + γ/f)
```

- **No self-loading (γ = 0):** ln f = 1, so **f_opt = e ≈ 2.718** and N_opt = ln F.
- **With self-loading:** the fixed-point equation gives f ≈ 3.18 for γ = 0.5, **3.59 for γ = 1**, 4.32 for γ = 2 (solved by iteration in a scratch script). The optimum is very flat, so designers commonly use f ≈ 4 to save area and power.

**Worked example 10: driving a 20 pF pad.** C_in = 10 fF, so F = 2000 and ln F = 7.60. Take γ = 1 and t_p0 = t_unit = 50 ps.

```text
f = e:      N = 7.6  → 8 stages (f = 2000^(1/8) = 2.59)
f = 3.59:   N = 7.60/1.278 = 5.95 → 6 stages (f = 2000^(1/6) = 3.55)

delay  N·t_p0·(1 + f/γ):
  N = 1:  50 ps × (1 + 2000)      = 100 ns
  N = 4:  4 × 50 × (1 + 6.69)     = 1.54 ns
  N = 6:  6 × 50 × (1 + 3.55)     = 1.36 ns   ← optimum
  N = 8:  8 × 50 × (1 + 2.59)     = 1.43 ns
  N = 10: 10 × 50 × (1 + 2.14)    = 1.57 ns
```

Check: the minimum is at N = 6 with f = 3.55, close to the predicted 3.59, and N = 5 to 8 are all within 5 % of it. The total input capacitance of the chain is C_in·(1 + f + … + f^(N−1)) = C_in·(F − 1)/(f − 1) ≈ C_in·F/(f − 1), so a larger f also means less area and switching energy. (If the chain must be non-inverting, choose an even N, accepting a slightly non-optimal f.)

### Low-swing signalling

The energy to charge a wire is C·V_swing·V_supply. Reducing the swing on long, heavily loaded wires (buses, bit lines, off-chip links) saves energy and also delay, because the driver has less voltage to move. Costs: a **receiver** (a sense amplifier or differential amplifier) is needed to restore full levels, noise margins shrink (often handled with **differential** signalling on two wires, which rejects common-mode noise and coupling), and generating a reduced supply may need extra circuitry.

**Worked example 11: bus energy.** C = 10 pF, V_DD = 3.3 V, swing 0.5 V.

```text
full swing:                     C·V_DD²      = 10 pF × 3.3² = 109 pJ per rising transition
0.5 V swing drawn from V_DD:     C·V_sw·V_DD = 10 pF × 0.5 × 3.3 = 16.5 pJ  (15 %)
0.5 V swing from a 0.5 V supply: C·V_sw²      = 10 pF × 0.25 = 2.5 pJ      (2.3 %)
```

## I/O and packaging basics

### The pad ring

Signals leave the die through bonding **pads** (of order 100 μm on a side in the mid-1990s) arranged around the periphery. A die whose size is set by the number of pads rather than by its core logic is **pad-limited**; otherwise it is **core-limited**. Each pad cell contains more than a metal square:

- **Output pads:** a tapered buffer chain (the previous section) sized for tens of pF of board and package load, often with tri-state control and with edge-rate control to limit di/dt; large devices are laid out with guard rings because they inject substrate current and are prone to **latch-up**.
- **Input pads:** **ESD protection** (diodes or clamp devices to both rails plus a series resistor, so that a static discharge of a few kV from handling is shunted away from the thin gate oxide), followed by a buffer, often a Schmitt trigger for slow or noisy inputs, and level conversion where the off-chip levels (e.g. TTL) differ.
- **Supply pads:** many, to share the supply current (electromigration, IR drop) and to put pin inductances in parallel (ground bounce). Separate supplies for noisy output drivers and the core are common.

### The package

The package carries the die, routes signals to the board, distributes power, and removes heat. Technologies of the period include dual-in-line (DIP) and quad flat packs (leads on two or four sides), pin-grid arrays (PGA, pins under the whole package), and the then-emerging ball-grid arrays (BGA) and **flip-chip** mounting (solder bumps over the whole die face, which removes bond wires, gives the lowest inductance and allows area-array pads). Multi-chip modules put several bare dies on one substrate. The electrical figures of merit are lead inductance (from of order 1 nH for short bumps and bonds to well over 10 nH for long leads of large through-hole packages), capacitance and pin count.

**Thermal resistance.** Junction temperature follows T_j = T_a + P·θ_ja, where θ_ja (°C/W) is the junction-to-ambient thermal resistance of package plus heat sink. Example: P = 2 W, θ_ja = 30 °C/W, T_a = 40 °C gives T_j = 100 °C; since electromigration lifetime and transistor speed both degrade with temperature, power, packaging and reliability must be designed together.

## Model selection

| Situation | Model | Delay estimate |
|---|---|---|
| Short wire, R_wire ≪ R_driver | Lumped C | 0.69·R_drv·(C_w + C_L) |
| Wire resistance comparable to driver, or L near L_crit | Distributed RC (π or few-segment ladder) | 0.69·R_drv·(C_w + C_L) + 0.38·R_wC_w + 0.69·R_wC_L |
| Branched nets | RC tree | 0.69 × Elmore τ_i = ∑ C_k·R_ik |
| Long global wires, L ≫ L_crit | Distributed RC with repeaters | linear in L, N_opt and s_opt above |
| t_r < 2.5·t_flight and R_line < 5·Z₀ (package, board, wide clock trunks) | Transmission line | flight time L/v, reflections, termination |
| Closely spaced parallel wires | Add coupling C_c × (0…2) | crosstalk ΔV via charge sharing |
| Supply network | Resistive grid + package L | I·R, L·di/dt |

Start with the simplest model that captures the dominant effect, check whether the neglected term (wire R, coupling, inductance) is really small using the quick tests above, and refine only where it is not. Elmore and lumped estimates are for design exploration; final timing comes from extracted parasitics and simulation.

## Common mistakes / exam traps

- Computing resistance from L/W without the sheet resistance of the *right* layer, or forgetting that R_□ already includes the thickness.
- Using only the parallel-plate capacitance for narrow wires; fringing is often more than half of the total.
- Using 0.69·RC for a distributed wire. The 50 % delay of a distributed line is 0.38·RC; its Elmore time constant is 0.5·RC.
- Weighting side-branch capacitors in an Elmore sum by their own full path resistance instead of the resistance **shared** with the path to the node of interest.
- Assuming wire delay scales linearly with length. Unrepeated RC delay is quadratic: twice the length, four times the wire delay.
- Applying transmission-line analysis to a narrow on-chip wire whose resistance is several Z₀, or ignoring it for package and board traces with fast edges.
- Treating coupling capacitance as a fixed ground capacitance: it counts 0 to 2 times depending on the neighbour's switching, and on a floating node it causes a permanent ΔV = ΔV_a·C_c/(C_c + C_g).
- Checking electromigration with the peak signal current of a bidirectional line instead of the DC/average current in supply lines; forgetting contacts and vias.
- Forgetting the return path: ground bounce affects ground *and* V_DD, and IR drop adds on both rails.
- In repeater optimization, forgetting that the segment count is N (repeaters plus the original driver) and that the optimum is flat; in tapered buffers, quoting f = e without stating that it ignores self-loading.

## Summary / cheat sheet

```text
Resistance      R = R_□·L/W,  R_□ = ρ/H;   Al ≈ 0.05 Ω/□, poly 20–40, silicided 2–4
Capacitance     C_pp = ε·W·L/t_di,  ε_ox = 0.0345 fF/μm;  fringing ~constant per length
                Sakurai–Tamaru: C/(εL) ≈ 1.15 W/H + 2.80 (T/H)^0.222;  min wire ≈ 0.1–0.2 fF/μm
Inductance      l·c = ε_r/c₀²;  v = c₀/√ε_r = 15 cm/ns (SiO₂);  Z₀ = √(l/c);  bond wire ≈ 1 nH/mm
Lumped C        t_p = 0.69·R_drv·C_total
Lumped RC       t_p = 0.69·RC,  t_r = 2.2·RC
Distributed RC  t_p = 0.38·RC,  t_r = 0.9·RC,  Elmore τ = RC/2;  delay ∝ L²
Driver + wire   t_p ≈ 0.69·R_s·(C_w + C_L) + 0.38·R_w·C_w + 0.69·R_w·C_L
Elmore tree     τ_i = ∑_k C_k·R_ik (shared path resistance)
T-line test     t_r < 2.5·L/v  and  R < 5·Z₀;   ρ = (Z_L − Z₀)/(Z_L + Z₀)
Crosstalk       floating: ΔV = ΔV_a·C_c/(C_c + C_g);  driven: ≈ R_v·C_c·ΔV_a/t_r;  Miller ×0…2
Electromigr.    J ≤ 0.5–1 mA/μm² (Al);  MTF ∝ J^−2·exp(E_a/kT)
IR drop         point load: I·R;  uniform load, one feed: I·R/2;  two feeds: I·R/8
Ground bounce   ΔV = L·di/dt;  triangle current: I_p = 2CV/t_r,  di/dt ≈ 4CV/t_r²
Repeaters       N_opt = L·√(0.38rc/(0.69R₀(C_d+C_g))),  s_opt = √(R₀c/(rC_g)),  delay linear in L
Tapered buffer  f^N = F;  f = e^(1+γ/f): e (γ = 0), ≈ 3.6 (γ = 1);  N = ln F/ln f
Low swing       E = C·V_sw·V_supply
Thermal         T_j = T_a + P·θ_ja
```

## Check yourself

A route is split into two equal RC segments with ideal separate drivers. What happens to their combined intrinsic delay? Approximately half the unsplit value, before real buffer and loading costs.

(Reason: each half has R/2 and C/2, so its distributed delay is 0.38·RC/4; two of them give 0.19·RC, half of 0.38·RC.)

### Practice problems

**1. (Recall: sheet resistance.)** A 3 mm long, 2 μm wide aluminium line has R_□ = 0.06 Ω/□. A 50 μm long, 0.8 μm wide silicided-poly gate line has R_□ = 3 Ω/□. Which has more resistance?

**Solution.** Aluminium: 3000/2 = 1500 squares × 0.06 = 90 Ω. Poly: 50/0.8 = 62.5 squares × 3 = 187.5 Ω. The short poly line has about twice the resistance of a line sixty times longer in metal.

**2. (Capacitance.)** Using the Sakurai–Tamaru model, find the capacitance per μm of a wire with W = 2 μm, T = 0.6 μm, H = 1 μm in oxide, and the total for a 5 mm route.

**Solution.** 1.15·2 + 2.80·0.6^0.222 = 2.30 + 2.50 = 4.80; × 0.0345 fF/μm = 0.166 fF/μm. Over 5000 μm: 0.83 pF. Fringing is 2.50/4.80 ≈ 52 % of the total even at twice the minimum width.

**3. (Distributed delay and splitting.)** A 6 mm wire has r = 0.08 Ω/μm and c = 0.2 fF/μm. Find its intrinsic 50 % delay and the delay if driven by an ideal source and split by one ideal (zero-delay, zero-load) buffer in the middle.

**Solution.** R = 480 Ω, C = 1.2 pF, RC = 576 ps; t = 0.38 × 576 ≈ 219 ps. Each half: R = 240 Ω, C = 0.6 pF, 0.38 × 144 = 54.7 ps; two halves ≈ 109 ps, half the original, matching the check-yourself rule.

**4. (Elmore tree.)** A driver of 1 kΩ feeds node A (50 fF). From A, a 2 kΩ wire leads to receiver B (100 fF) and a 500 Ω wire to receiver C (20 fF). Find the Elmore delays to B and C and which receiver is critical.

**Solution.** τ_B = 1k·50f + (1k + 2k)·100f + 1k·20f = 50 + 300 + 20 = 370 ps (t_p ≈ 255 ps). τ_C = 1k·50f + 1k·100f + (1k + 0.5k)·20f = 50 + 100 + 30 = 180 ps (t_p ≈ 124 ps). B is critical. Note the 100 fF load on the other branch still contributes 100 ps to C's delay through the shared 1 kΩ.

**5. (Crosstalk on a dynamic node.)** A precharged dynamic node has 30 fF to ground and runs next to a 5 V aggressor with 6 fF of coupling. The following inverter switches at 2.5 V. Is the node safe if it starts at 5 V and the aggressor falls? How much coupling could be tolerated for a 1 V margin to the switching point?

**Solution.** ΔV = 5 × 6/36 = 0.83 V, so the node drops to 4.17 V: safe, with 1.67 V of margin. For the node to stay at or above 3.5 V the drop must not exceed 1.5 V: C_c/(C_c + 30) ≤ 0.3 ⇒ C_c ≤ 0.3·30/0.7 ≈ 12.9 fF.

**6. (Electromigration and IR drop.)** A 4 mm ground rail, 0.7 μm thick Al (R_□ = 0.04 Ω/□), must carry 15 mA drawn uniformly along it from one pad at one end. J_max = 0.8 mA/μm². Find the minimum width for electromigration and the IR drop at the far end for that width. Then size the rail for at most 50 mV drop.

**Solution.** The full 15 mA flows at the pad end: area ≥ 15/0.8 = 18.75 μm², W ≥ 18.75/0.7 ≈ 26.8 μm. Then R = 0.04 × 4000/26.8 = 5.97 Ω and ΔV = R·I/2 = 5.97 × 0.015/2 ≈ 45 mV. That already meets the 50 mV target; IR drop alone would require R ≤ 2·0.05/0.015 = 6.67 Ω, i.e. W ≥ 0.04 × 4000/6.67 = 24 μm, so electromigration sets the width (27 μm).

**7. (Ground bounce.)** A chip has 16 outputs, each switching 30 pF through 3.3 V with t_r = 3 ns. How many ground pins of 6 nH (assume no mutual inductance) keep the bounce below 0.4 V when all switch together?

**Solution.** Per output: I_p = 2 × 30 pF × 3.3/3 ns = 66 mA; di/dt = 66 mA/1.5 ns = 44 mA/ns. Total: 16 × 44 = 704 mA/ns. With n pins: ΔV = (6 nH/n) × 0.704 A/ns = 4.22/n V ≤ 0.4 ⇒ n ≥ 10.6, so 11 ground pins (or slower edges: doubling t_r cuts di/dt by four).

**8. (Repeaters.)** For the wire of worked example 9 but only 8 mm long, find N_opt, s_opt and the optimized delay, and compare with the unrepeated wire driven by a size-71 inverter.

**Solution.** N_opt = 8000 × 3.71e-4 ≈ 2.97 → 3; s_opt = 71 (independent of L). Terms with N = 3: 0.69·3·10k·6f = 124 ps; 0.69·10k·(0.15f·8000)/71 = 117 ps; 0.38·0.1·0.15f·8000²/3 = 122 ps; 0.69·(0.1·8000)·71·3f = 118 ps; total ≈ 480 ps. Unrepeated (N = 1): 41 + 117 + 365 + 118 ≈ 641 ps. The gain is smaller (25 %) than for 20 mm (59 %) because the quadratic term is smaller for shorter wires; repeaters only pay off for wires several times L_crit.

**9. (Tapered buffer.)** An on-chip clock driver must drive 5 pF from a gate with C_in = 20 fF. With negligible self-loading and t_unit = 40 ps, how many stages and what delay? What if γ = 1?

**Solution.** F = 250, ln F = 5.52. γ = 0: f = e, N = 5.5; try N = 5 (f = 250^(1/5) = 3.02): t = 5 × 3.02 × 40 = 604 ps; N = 6 (f = 2.51): 6 × 2.51 × 40 = 603 ps; either is optimal (≈ 600 ps, e·ln F·t_unit = 600 ps). γ = 1: f ≈ 3.59, N = 5.52/1.278 = 4.3 → try N = 4 (f = 3.98): 4 × (1 + 3.98) × 40 = 797 ps; N = 5: 5 × 4.02 × 40 = 804 ps; choose 4 stages if an even (non-inverting) count is acceptable, ≈ 0.8 ns.

**10. (Model selection.)** A 3 cm board trace (ε_r = 4.5) is driven by an output with 1 ns edges; its resistance is 1 Ω and Z₀ = 60 Ω. Is it a transmission line? What termination would you use with a 20 Ω driver?

**Solution.** v = 30 cm/ns / √4.5 ≈ 14.1 cm/ns, t_flight ≈ 3/14.1 = 0.21 ns; 2.5 × 0.21 = 0.53 ns < 1 ns, so by the rule of thumb the edge is slow enough to treat the trace as lumped, though marginally (some ringing may appear). R = 1 Ω ≪ 5·Z₀, so if edges become faster than about 0.5 ns it behaves as a lossless line. Series termination: add 60 − 20 = 40 Ω at the driver so that source impedance equals Z₀; the reflection from the open receiver then completes the full swing with no further reflections.

## Paired lab

Model unbuffered versus repeated uniform RC delay. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/08-interconnect.py)
- [Rust](../examples/rust/08-interconnect.rs)
