# 1. Introduction

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Explain why integration lowers cost per function, delay and energy per signal, and do Moore's-law growth arithmetic (doubling time, growth factor, projections).
- Name the levels of abstraction in digital design (system, module, gate, circuit, device, layout), say what each one hides, and recognise when that hiding breaks down.
- Split the cost of an IC into fixed (non-recurring) and variable parts, and compute dies per wafer, die yield, die cost and cost per packaged, tested part.
- Define V_OH, V_OL, V_IL, V_IH, V_M, noise margins, the regenerative property, fan-in and fan-out, and read them off a voltage-transfer characteristic (VTC).
- Define t_pLH, t_pHL, t_p, rise and fall time, and derive the 0.69RC and 2.2RC results for a first-order RC stage.
- Compute peak and average power, dynamic power C·V²·f, the power-delay product (PDP) and the energy-delay product (EDP), and use them to compare designs.

## Why integrate?

On-chip connections replace many board traces and component pins, often reducing latency and energy per signal. Fabrication separates design cost from replication cost; whether this is economical still depends on yield, packaging, and volume.

### A short history (background)

- 1947–1958: the point-contact and then the bipolar junction transistor replace vacuum tubes; circuits are still built from discrete parts wired on boards.
- 1958–1959: the first integrated circuits (Kilby's germanium circuit with external wire bonds; Noyce's planar silicon process with on-chip metal wiring). The planar process is the ancestor of every process described in Chapter 2.
- 1960s: bipolar logic families dominate (RTL, DTL, then TTL; ECL for the fastest machines). Integration grows from a few gates per chip (SSI) to hundreds (MSI).
- 1970s: MOS takes over high-density parts because a MOS transistor is smaller and simpler to make. The first microprocessors (Intel 4004, 1971, about 2300 transistors) use PMOS and then NMOS. NMOS logic draws static current whenever a pull-down is on, so power density becomes the limit as integration reaches LSI and VLSI.
- 1980s onward: CMOS, which draws (almost) no static current, becomes the dominant digital technology. Bipolar ECL survives in the very-high-speed niche, BiCMOS combines both, and GaAs is used for some very fast parts (Chapter 5 treats these).

The lesson for this course: the "winning" technology changed each time power or density, not raw speed, became the binding constraint.

### Moore's law, with arithmetic

The empirical observation (Gordon Moore, 1965, revised 1975) is that the number of transistors on the most complex chips doubles at a roughly constant interval T_d, historically between 18 months and 2 years. As formulas:

```text
N(t) = N(t0) · 2^((t − t0)/T_d)

number of doublings     = log2( N(t)/N(t0) )
doubling time           T_d = (t − t0) / log2( N(t)/N(t0) )
annual growth factor    g = 2^(1/T_d)          (T_d in years)
```

Annual growth factors worth remembering: T_d = 2 years gives g = √2 ≈ 1.41 (41 % per year); T_d = 1.5 years gives g = 2^(2/3) ≈ 1.59 (59 % per year).

Where the growth comes from: (1) smaller features: each process generation scales linear dimensions by about 0.7, so the area of one transistor scales by 0.7² ≈ 0.49, i.e. halves; (2) larger dies, made affordable by lower defect densities; (3) denser circuit and layout styles. Chapter 2's lambda rules make the first point concrete: if every rule is a multiple of λ, shrinking λ by 0.7 halves the area of every cell.

#### Worked example 1: doubling time from two data points

The Intel 4004 (1971) had about 2300 transistors; the Pentium (1993) about 3.1 million. Find the doubling time, then project.

```text
ratio            = 3.1e6 / 2300               = 1348
doublings        = log2(1348) = ln(1348)/ln 2 = 7.206/0.693 = 10.40
doubling time    = 22 years / 10.40           = 2.12 years
```

Check: 2^10.40 ≈ 1351 ≈ 1348. Projection: a 1 million-transistor chip in 1990 with T_d = 2 years predicts 1e6 · 2^(10/2) = 32 million transistors in 2000; with T_d = 1.5 years it predicts 1e6 · 2^(10/1.5) ≈ 100 million. A small change in T_d changes a ten-year projection by a factor of 3, so state the assumed T_d whenever you quote such a number.

### Why integration pays

- **Cost per function.** Once masks exist, a processed wafer costs roughly the same whatever is printed on it, so more functions per die means lower cost per function (until yield falls; see the cost section).
- **Speed.** An on-chip wire has femtofarads of capacitance; a package pin plus a board trace has picofarads. Signals that stay on-chip switch faster and need smaller drivers.
- **Energy.** Energy per transition is proportional to C·V² (derived below); smaller C per signal means less energy.
- **Reliability.** Fewer solder joints and connectors, which are the classic failure points of board-level systems.

## Abstraction and scope

Treat functionality, circuit structure, and physical geometry as related descriptions with different failure modes. A correct Boolean expression does not tell you whether a long line will deliver a usable edge before setup time.

### Levels of abstraction

| Level | Typical description | What it hides |
|---|---|---|
| System | instruction set, algorithm, block diagram | how blocks are built |
| Module (register-transfer) | adders, registers, memories, buses | gate structure |
| Gate | NAND, NOR, flip-flop netlists | transistor sizes, voltages, timing details |
| Circuit | transistor netlist with sizes; voltages and currents | geometry and process physics |
| Device | transistor and junction physics (Chapter 2) | nothing more fundamental for our purposes |
| Layout (physical) | mask polygons obeying design rules | nothing: it is what goes to fabrication |

A useful companion picture is the "Y-chart": each design object can be described in a behavioral view (what it does), a structural view (what it is built from) and a physical view (where it sits). Design proceeds by moving between views and down in level.

### Why the abstraction is not enough

Abstraction lets a designer reason about a million-gate chip, but each level assumes something that the level below must guarantee:

- the gate level assumes a fixed delay per gate, but delay depends on fan-out and on wire length, which only exist after layout (Chapter 8);
- the logic level assumes clean 0s and 1s, but noise, charge sharing and leakage can corrupt a stored or dynamic node (Chapters 4, 6, 10);
- the circuit level assumes a device model, but short-channel effects change that model as transistors shrink (Chapter 2).

The "design perspective" of this course is that a digital designer must be able to drop down a level whenever the assumption of the level above fails. Expect exam questions that ask which level's assumption broke in a given failure.

## Design quality

Compare area, delay, energy, and robustness at a fixed workload. Propagation delay and rise time are distinct. Define noise margin from guaranteed source and receiver thresholds, not from a nominal midpoint.

### Cost

**Fixed (non-recurring, NRE) cost** is paid once, independent of how many parts are sold: design and verification effort (engineer-years), CAD tools and computers, the mask set, prototype runs, and indirect overhead (buildings, marketing, management). **Variable (recurring) cost** is paid per part: the die, the package, testing and assembly.

```text
cost per IC = variable cost per IC + fixed cost / volume
```

At low volume the fixed term dominates, so reduce design effort (semicustom styles, Chapter 11). At high volume the variable term dominates, so reduce die area and raise yield (custom design).

**Variable cost in detail.**

```text
variable cost per IC = (die cost + die test cost + packaging cost) / final test yield

die cost        = wafer cost / (dies per wafer × die yield)

dies per wafer  ≈ π·(d/2)² / A  −  π·d / √(2·A)
                  (d = wafer diameter, A = die area; the second term
                   approximates the partial dies lost around the edge)

die yield       = (1 + D·A/α)^(−α)
                  (D = defects per unit area; α ≈ 3, a process-complexity
                   parameter; as α → ∞ this tends to the Poisson model e^(−D·A))
```

Why the yield formula has this shape: with defects scattered at random at density D, a die of area A contains D·A defects on average and works only if it contains none. A pure Poisson model gives e^(−DA), which is too pessimistic because real defects cluster; the negative-binomial form with α ≈ 3 models clustering. Either way, yield falls quickly with area, so die cost grows faster than linearly in area.

#### Worked example 2: die cost and the penalty for a large die

Wafer: 15 cm diameter, cost $1000. Defect density D = 1 defect/cm², α = 3. Compare A = 1 cm² and A = 2 cm².

```text
A = 1 cm²:
  dies per wafer = π·7.5²/1 − π·15/√2      = 176.7 − 33.3 = 143.4
  die yield      = (1 + 1·1/3)^(−3)        = (4/3)^(−3)    = 0.422
  good dies      = 143.4 × 0.422           = 60.5
  die cost       = 1000 / 60.5             = $16.5

A = 2 cm²:
  dies per wafer = π·7.5²/2 − π·15/√4      = 88.4 − 23.6 = 64.8
  die yield      = (1 + 2/3)^(−3)          = 0.216
  good dies      = 64.8 × 0.216            = 14.0
  die cost       = 1000 / 14.0             = $71.5
```

Doubling the area multiplied the die cost by 71.5/16.5 ≈ 4.3: fewer dies per wafer (×0.45) and lower yield (×0.51). Now add $5 for test and $3 for packaging, with a final test yield of 95 %, for the 1 cm² die: (16.5 + 5 + 3)/0.95 = $25.8 per part. Add a fixed cost of $2 million: at 10 000 parts the cost per IC is 2e6/1e4 + 25.8 = $225.8; at 1 million parts it is $27.8.

### Functionality and robustness

A digital gate is characterized statically by its **voltage-transfer characteristic** V_out = f(V_in).

- **V_OH, V_OL**: the nominal high and low output levels (the output when the input is at the opposite nominal level). The logic swing is V_OH − V_OL.
- **V_M** (switching threshold): the point where V_in = V_out.
- **V_IL, V_IH**: the input levels at which the slope dV_out/dV_in = −1. Between them lies the transition region, where the gain magnitude exceeds 1 and a small input change gives a larger output change. Inputs below V_IL are read as 0 and inputs above V_IH as 1.
- **Noise margins**: NM_L = V_IL − V_OL and NM_H = V_OH − V_IH. They are the amount of noise that can be added to a nominal output before the next gate's input leaves the range it is guaranteed to interpret correctly.

Why the slope −1 points: outside them the gain magnitude is below 1, so noise at the input is attenuated at the output; inside them it is amplified. These two points are therefore the natural edges of the "safe" input ranges.

**Noise sources** in digital circuits: capacitive coupling between neighbouring wires (crosstalk), inductive coupling and L·di/dt noise on supply and ground lines, supply-voltage drops (IR drop) and, in some circuit styles, charge sharing and leakage. Much of this noise scales with the signal swing, so a gate with large margins but a tiny swing is not necessarily robust; robustness is better described by **noise immunity**, the ability to reject noise rather than merely tolerate it.

**Regenerative property.** A gate is regenerative if a disturbed signal returns to a nominal level after passing through a few gates. A chain of identical inverters is regenerative when the VTC has |gain| > 1 in the transition region and |gain| < 1 near the nominal levels: each stage pushes a value near V_M further away from V_M and squeezes a value near a rail closer to that rail. Graphically, plot the VTC and its mirror image in the line V_out = V_in, and follow the staircase between them; it converges to V_OH/V_OL rather than to V_M.

Other properties of a well-behaved gate: **directivity** (outputs do not affect inputs); a large **fan-out** (the number of gate inputs one output can drive while keeping its levels and speed acceptable); and modest **fan-in** (the number of inputs; large fan-in slows a gate, Chapter 4). The "ideal gate" has infinite gain in the transition region, V_M at mid-swing, NM_L = NM_H = half the swing, zero output resistance and infinite input resistance.

#### Worked example 3: reading margins from a smooth VTC

Take a model gate with V_DD = 5 V and VTC V_out = 2.5·(1 − tanh(2·(V_in − 2.2))).

```text
slope:      dV_out/dV_in = −5 · sech²(2(V_in − 2.2))
slope = −1: sech²(u) = 1/5  ⇒  cosh(u) = √5  ⇒  u = ±acosh(2.236) = ±1.4436
            V_in = 2.2 ± 1.4436/2  ⇒  V_IL = 1.478 V,  V_IH = 2.922 V
levels:     V_OH = f(0 V) = 4.9992 ≈ 5.0 V,   V_OL = f(5 V) = 0.00007 ≈ 0 V
margins:    NM_L = V_IL − V_OL = 1.48 V,   NM_H = V_OH − V_IH = 2.08 V
threshold:  V_M solves f(V) = V  ⇒  V_M ≈ 2.25 V (gain there ≈ −4.95)
```

Note that V_M is not 2.2 V (the centre of the tanh) because V_M is defined by V_in = V_out. Regeneration check: feed V_in = 2.0 V (slightly below V_M) into a chain of these gates. The successive outputs are 3.45 V, 0.034 V, 4.999 V, 0.0001 V: within three stages the signal is back at a rail. (Values from a numerical solution of the stated model.)

### Performance

- **t_pHL** (t_pLH): the time from the 50 % point of the input edge to the 50 % point of the falling (rising) output edge.
- **t_p = (t_pLH + t_pHL)/2**: the average propagation delay of the gate.
- **t_r, t_f**: rise and fall times of a signal, usually measured from 10 % to 90 % of the swing. They describe the edge shape, not the gate delay.
- **Ring oscillator**: an odd number N of inverters in a loop oscillates with period T = 2·N·t_p. A transition needs N·t_p to travel once round the ring and comes back inverted, so a full period takes two trips. It is the standard way to measure t_p on silicon.

**First-order RC stage.** Many gates are first approximated as a resistor R charging a load C. For a step input of size V, v_out(t) = V·(1 − e^(−t/RC)).

```text
50 % point:  1 − e^(−t/RC) = 0.5  ⇒  t = RC·ln 2  = 0.69·RC
10 % point:  t10 = RC·ln(1/0.9) = 0.105·RC
90 % point:  t90 = RC·ln 10     = 2.303·RC
rise time:   t_r = t90 − t10 = RC·ln 9 = 2.2·RC
```

#### Worked example 4: delays and a ring oscillator

A driver with R = 2 kΩ drives C = 100 fF: t_p = 0.69 · 2e3 · 100e-15 = 138 ps and t_r = 2.2 · 2e3 · 100e-15 = 440 ps. A ring of 11 inverters with t_p = 0.2 ns has T = 2 · 11 · 0.2 ns = 4.4 ns, i.e. f = 227 MHz. Conversely, measuring 227 MHz on an 11-stage ring gives t_p = 1/(2 · 11 · 227 MHz) = 0.2 ns.

### Power and energy

- **Peak power** P_peak = i_peak · V_supply: sizes the supply and ground wires (IR drop, electromigration).
- **Average power** P_av = (1/T)·∫ i_supply(t)·V_supply dt: sets battery life and cooling.
- **Static power**: drawn when nothing switches (NMOS or pseudo-NMOS pull-up current, ECL bias current, leakage).
- **Dynamic power**: drawn when nodes are charged and discharged.

**Why C·V² per cycle.** Charging a capacitor C from 0 to V through any resistance draws charge Q = C·V from the supply, so the supply delivers E = Q·V = C·V². The capacitor stores only C·V²/2; the other C·V²/2 is dissipated in the charging resistance, whatever its value. Discharging dissipates the stored C·V²/2 in the pull-down. So one full 0→1→0 cycle costs C·V², and a node that makes f such cycles per second dissipates

```text
P_dyn = C · V² · f
```

**Figures of merit.**

```text
PDP = P_av · t_p      (energy per switching event; with the gate switching at
                       its maximum rate f = 1/(2·t_p), PDP = C·V²/2)
EDP = PDP · t_p = P_av · t_p²
```

PDP alone rewards a gate that is slow but frugal: lowering V_DD lowers PDP almost without limit until the gate stops working. EDP penalizes delay twice and has a real optimum, so it is a fairer single number for comparing implementations of the same function.

#### Worked example 5: dynamic power of a chip and energy per gate

A chip has 2 nF of total node capacitance, of which on average 10 % makes a full charge/discharge cycle each clock period (activity 0.1). V_DD = 5 V, f = 50 MHz.

```text
P = 0.1 · 2e-9 F · (5 V)² · 50e6 Hz = 0.25 W
```

A single gate output with C_L = 50 fF at 5 V costs C·V² = 1.25 pJ per full cycle, i.e. 0.625 pJ per transition. Halving V_DD to 2.5 V divides both numbers by 4, at a cost in delay (Chapter 3).

## Design workflow

Write the contract, model the critical paths and their capacitance, estimate energy, then refine against actual device and layout data. Reuse a cell only when its characterized operating conditions cover your application.

### A typical flow

1. **Specification**: function, interfaces, clock rate, power budget, package, cost target and volume (volume decides the design style, Chapter 11).
2. **Architecture**: block diagram, pipelining, memory organization; first estimates of area, delay and power.
3. **Register-transfer description**, often in an HDL such as VHDL or Verilog, verified by simulation.
4. **Logic and circuit design**: synthesis or hand design of gates; sizing of critical paths; circuit simulation of critical cells.
5. **Physical design**: floorplan, placement, routing, power and clock distribution.
6. **Verification**: design-rule check (DRC), layout-versus-schematic (LVS), extraction of parasitics, timing and power re-verification.
7. **Fabrication, test and characterization**: manufacturing test screens out defective dies; characterization measures speed and power over voltage and temperature.

The steps loop back: a timing failure after extraction may force resizing, re-placement or even a new architecture. Top-down design (refine from the specification downwards) is usually combined with bottom-up characterization (build and measure a cell library, then use it as a black box).

### Estimate before you build

A designer is expected to make back-of-the-envelope estimates before any simulation: the delay of the critical path from gate counts and t_p per gate; the power from C·V²·f with an activity estimate; the area from a transistor count and a density figure. These estimates catch architectural mistakes while they are cheap to fix. Example: a 10-stage critical path with t_p = 0.4 ns per stage plus 1 ns of register overhead gives a minimum period of 10 · 0.4 + 1 = 5 ns, i.e. at most 200 MHz. If the specification says 300 MHz, the architecture must change (for instance, by pipelining); resizing transistors will not close a 50 % gap.

## Common mistakes / exam traps

- Using rise time (10–90 %) where propagation delay (50 %–50 %) is asked, or vice versa: 2.2RC is not 0.69RC.
- Defining V_IL and V_IH at V_M, or at fixed fractions of V_DD. They are the unity-gain (slope −1) points of the VTC.
- Pairing the wrong levels in a noise margin: NM_L uses the driver's V_OL and the receiver's V_IL; NM_H uses the driver's V_OH and the receiver's V_IH.
- Forgetting the edge-loss term in dies per wafer, or using the diameter where the formula needs the radius (π·(d/2)²).
- Assuming die cost is proportional to area. Because yield also falls, cost grows faster than area (×4.3 for ×2 area in Worked example 2).
- Spreading fixed cost over all dies instead of over sold, good parts, or forgetting the final test yield.
- Writing P = C·V²·f/2 for a node that makes f full cycles per second. The 1/2 belongs to the energy per transition, not to a full charge/discharge cycle.
- Saying the charging resistance changes the energy dissipated. It changes the time, not the energy (C·V²/2 per charge).
- Ring-oscillator period: T = 2·N·t_p, not N·t_p.
- Quoting a Moore's-law projection without stating the doubling time.

## Summary / cheat sheet

```text
Moore:        N(t) = N0 · 2^((t−t0)/Td);  Td = Δt / log2(ratio);  growth/yr = 2^(1/Td)
Scaling:      linear ×0.7 per generation  ⇒  area per transistor ×0.49

Cost:         cost/IC = variable + fixed/volume
              variable = (die + test + package) / final test yield
              die cost = wafer cost / (dies per wafer · die yield)
              dies/wafer ≈ π(d/2)²/A − π·d/√(2A)
              die yield = (1 + D·A/α)^(−α),  α ≈ 3

VTC:          V_IL, V_IH at dVout/dVin = −1;  V_M at Vin = Vout
              NM_L = V_IL − V_OL;  NM_H = V_OH − V_IH
              regenerative: |gain| > 1 in transition region, < 1 near the rails

Timing:       t_p = (t_pLH + t_pHL)/2;  t_r, t_f measured 10–90 %
              RC stage: t_p = 0.69 RC;  t_r = 2.2 RC
              ring oscillator: T = 2 · N · t_p

Power:        P_peak = i_peak · V;  P_av = (1/T)∫ i·V dt
              energy from supply per 0→1 charge = C V² (half stored, half dissipated)
              P_dyn = C V² f   (f = full cycles per second)
              PDP = P_av · t_p  (= C V²/2 at f_max);  EDP = PDP · t_p
```

## Practice problems

**1.** A processor family grew from 275 000 transistors in 1985 to 5.5 million in 1995. (a) Find the doubling time. (b) Using that doubling time, how many transistors would you predict for 2001?

**Solution.** (a) Ratio = 5.5e6/2.75e5 = 20; log2(20) = 4.32 doublings in 10 years, so T_d = 10/4.32 = 2.31 years. (b) Six more years is 6/2.31 = 2.59 doublings: 5.5e6 · 2^2.59 = 5.5e6 · 6.03 ≈ 33 million transistors.

**2.** A process generation scales all linear dimensions by 0.7. (a) By what factor does the area of a fixed design shrink? (b) How many generations are needed to fit 8 times as many transistors on the same die area?

**Solution.** (a) 0.7² = 0.49, about a halving. (b) Density grows by 1/0.49 = 2.04 per generation; 2.04^n = 8 gives n = ln 8 / ln 2.04 = 2.08/0.713 = 2.9, so three generations.

**3.** A 20 cm wafer costs $1500. The die is 1.5 cm², the defect density is 0.6 cm⁻² and α = 3. Compute dies per wafer, die yield and die cost.

**Solution.** Dies per wafer = π·10²/1.5 − π·20/√3 = 209.4 − 36.3 = 173.2. Yield = (1 + 0.6·1.5/3)^(−3) = 1.3^(−3) = 0.455. Good dies = 173.2 · 0.455 = 78.8. Die cost = 1500/78.8 = $19.0.

**4.** Two design options for the same product: option A has a fixed cost of $400 000 and a variable cost of $12 per part; option B has a fixed cost of $1.2 million and a variable cost of $7 per part. At what volume do they cost the same, and which should you choose for 100 000 parts?

**Solution.** 400 000 + 12V = 1 200 000 + 7V gives 5V = 800 000, V = 160 000 parts. At 100 000 parts, A costs 4 + 12 = $16 per part and B costs 12 + 7 = $19 per part, so choose A. Above 160 000 parts, B wins.

**5.** A gate has V_OH = 3.3 V and V_OL = 0.15 V, and its VTC has slope −1 at V_in = 1.2 V and V_in = 1.9 V. (a) Give the noise margins. (b) A designer claims the gate is "more robust" than another gate with the same margins because its swing is larger. Comment.

**Solution.** (a) V_IL = 1.2 V and V_IH = 1.9 V, so NM_L = 1.2 − 0.15 = 1.05 V and NM_H = 3.3 − 1.9 = 1.4 V. (b) Margins only say how much noise can be tolerated. If much of the noise (crosstalk, supply bounce) scales with the swing, a larger swing also brings larger noise, so equal margins with a larger swing can mean lower relative robustness. The fair comparison is noise immunity: the margins compared with the noise actually coupled in.

**6.** A gate's output is modelled as 5 kΩ charging 60 fF. Find t_p and t_r. A 21-stage ring oscillator built from such gates (assume equal rise and fall delays) would oscillate at what frequency?

**Solution.** RC = 5e3 · 60e-15 = 0.3 ns. t_p = 0.69 · 0.3 = 0.207 ns; t_r = 2.2 · 0.3 = 0.66 ns. f = 1/(2 · 21 · 0.207 ns) = 1/(8.69 ns) = 115 MHz.

**7.** A 1 pF bus line swings from 0 to 3.3 V and makes 20 million full cycles per second. (a) What energy does the supply deliver per 0→1 transition, and how much of it is dissipated during that transition? (b) What is the average power? (c) If the driver's on-resistance is halved, what changes?

**Solution.** (a) E = C·V² = 1e-12 · 10.89 = 10.9 pJ is drawn from the supply; half (5.4 pJ) is dissipated in the pull-up during charging and half is stored, to be dissipated in the pull-down on the 1→0 transition. (b) P = C·V²·f = 10.9e-12 · 20e6 = 0.218 mW. (c) The time constant halves (faster edges); the energy and the average power are unchanged, because C·V²/2 per transition does not depend on R.

**8.** Design X: P_av = 2 mW, t_p = 1 ns. Design Y: P_av = 0.5 mW, t_p = 3 ns (same function, each measured at its own maximum rate). Compare PDP and EDP and say which design each metric favours.

**Solution.** PDP_X = 2e-3 · 1e-9 = 2 pJ; PDP_Y = 0.5e-3 · 3e-9 = 1.5 pJ, so Y uses less energy per operation. EDP_X = 2 pJ · 1 ns = 2e-21 J·s; EDP_Y = 1.5 pJ · 3 ns = 4.5e-21 J·s, so X is better when delay and energy matter equally. Which to choose depends on the specification (battery-limited or throughput-limited).

## Check yourself

If A consumes 3 nJ in 20 ns and B consumes 2 nJ in 30 ns, which should you pick? A wins latency, B wins energy, and both have the same energy-delay product; other constraints decide.

(Check: 3 nJ · 20 ns = 2 nJ · 30 ns = 6e-17 J·s.)

## Paired lab

Pareto-filter candidate metrics. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/01-introduction.py)
- [Rust](../examples/rust/01-introduction.rs)
