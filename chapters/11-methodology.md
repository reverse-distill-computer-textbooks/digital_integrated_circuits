# 11. Design Methodologies

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After this chapter you should be able to:

- Classify implementation styles (full custom; cell-based: standard cells, compiled cells and module generators; array-based: gate arrays and sea-of-gates; programmable: PLAs and FPGAs) by what is pre-fabricated, what is customized, how many masks are needed, and what that means for density, speed, NRE and turnaround.
- Size a PLA, estimate standard-cell area, and count look-up tables for a simple FPGA mapping.
- Describe the design flow from specification to layout, including high-level synthesis (scheduling, allocation), logic synthesis (two-level and multilevel optimization, technology mapping) and physical design (partitioning, floorplanning, placement, routing).
- Order the simulation and verification levels by speed and accuracy, and say what static timing analysis, equivalence checking, DRC, ERC, LVS and extraction each prove and do not prove.
- Generate a test for a stuck-at fault, compute fault coverage and defect level, and explain scan design, BIST (LFSR, signature analysis) and boundary scan, including test-time arithmetic.
- Compare total cost per part across styles as a function of volume and find break-even volumes.

## Design styles

Full custom invests engineering effort to extract density, performance, or analog behavior. Standard cells and programmable fabrics trade this control for reuse and shorter development, especially at low volumes.

### The taxonomy

```text
Digital implementation styles
├── Custom (every mask designed for this chip)
└── Semicustom
    ├── Cell-based (all masks still custom, but built from pre-designed cells)
    │   ├── Standard cells
    │   └── Compiled cells / macrocells (module generators: RAM, ROM, PLA, datapath)
    └── Array-based (part or all of the silicon pre-fabricated)
        ├── Pre-diffused: gate arrays, sea-of-gates (only interconnect masks custom)
        └── Pre-wired / programmable: PLDs, PLAs, FPGAs (no custom masks at all)
```

| Style | Custom masks | Density / speed | NRE | Turnaround after design |
|---|---|---|---|---|
| Full custom | all (≈ 10–15) | best | highest (engineering) | months |
| Standard cells | all | good (≈ 1.5–2× custom area is typical) | high (masks + moderate engineering) | months |
| Gate array / sea-of-gates | metal and contacts/vias only (≈ 2–5) | moderate; unused transistors waste area | low–moderate | weeks |
| FPGA / PLD | none (programmed in the field) | lowest; programmable switches add R and C | none for silicon (tools, design time only) | minutes to hours |

The density factors in the table are rough orders of magnitude for comparison, not fixed laws.

### Full custom

Every transistor is sized and every polygon placed by hand or with low-level tools, usually under a hierarchy of hand-crafted cells. Used for high-volume parts (microprocessors, memories), for the critical datapaths and memory arrays of otherwise semicustom chips, and for analog and mixed-signal blocks. The cost is design time and the risk of errors; regularity (repeating one carefully designed bit-slice many times) is what makes custom design of large blocks feasible.

### Standard cells

A **library** of pre-designed, pre-characterized gates (inverters, NAND/NOR/AOI/OAI gates, multiplexers, flip-flops, adders, I/O pads) is drawn with a common **cell height** and with supply rails at the same position, so cells abut in **rows** and their rails connect automatically. Cell widths vary with complexity. Rows are separated by **routing channels** (in two- and three-metal processes); signals cross a row through **feedthrough** cells or, with more metal layers, are routed over the cells (over-the-cell routing), which shrinks or removes the channels.

Each cell is characterized for timing and power, classically with a linear delay model such as

```text
t_p = t_intrinsic + R_drive · C_load        (separately for rising and falling outputs)
C_load = Σ input capacitances of fan-out cells + estimated wire capacitance
```

so that a gate-level timing analyzer can compute path delays without transistor simulation. A cell is only valid inside its characterized range (load, input slope, supply, temperature).

#### Worked example 1: estimating standard-cell block area

A block has 10 000 cells of average width 8 µm and height 40 µm, placed in 40 rows. Each routing channel needs on average 15 tracks at a metal pitch of 3.6 µm; there are 41 channels (one between each pair of rows and one at each edge).

```text
row length       = 10 000 · 8 µm / 40          = 2000 µm
channel height   = 15 · 3.6 µm                 = 54 µm
block height     = 40 · 40 µm + 41 · 54 µm     = 1600 + 2214 = 3814 µm
block area       = 2000 µm · 3814 µm           = 7.63 mm²
cell area        = 10 000 · 8 · 40 µm²         = 3.2 mm²   (42 % of the block)
```

More than half of the block is wiring. This is why extra metal layers and over-the-cell routing, which shrink the channels, translate directly into smaller standard-cell chips.

### Compiled cells and module generators

Highly regular structures are not built from gates but produced by **generators** that tile a few hand-designed leaf cells according to parameters: memory compilers (RAM and ROM of a given number of words and bits), PLA generators, multiplier and register-file generators, and **datapath compilers** that place bit-slices of adders, shifters and registers in a regular array with the data bus running across the slices and control signals running along them. The result is close to custom density with semicustom design effort; the generator itself is a large one-time investment.

### Gate arrays and sea-of-gates

A **gate array** is a pre-fabricated master wafer containing an array of identical, unconnected transistors (often in groups suitable for a 2-input NAND or similar) and I/O cells. Wafers are processed up to, but not including, the contacts and metal, and stockpiled. A customer design only defines the contact, metal and via masks, so fewer masks are paid for and the chip comes back in weeks.

- **Channelled gate arrays** have rows of transistors separated by fixed routing channels; the channel width is fixed in advance, so a design that needs more tracks cannot be routed.
- **Channelless (sea-of-gates)** arrays fill the die with transistors; routing runs over unused transistors, which are sacrificed. This gives a higher raw gate count and more flexible routing.

**Utilization** (gates actually used ÷ gates available) is the key figure: it is limited by routability and is commonly well below 100 % (sea-of-gates often lower than channelled arrays). Gate arrays are also slower and larger than standard cells for the same logic, because transistor sizes and positions are fixed (for example, a flip-flop must be built from generic transistors).

Sizing example: a design of 45 000 gates with an expected routable utilization of 70 % needs a master of at least 45 000/0.70 = 64 300 gates; from a family of 50k, 70k and 100k masters, choose 70k.

### Programmable logic arrays (PLAs)

Any set of Boolean functions can be written as sums of products. A **PLA** implements this directly with two regular planes: an **AND plane** that forms p product terms from the n inputs and their complements, and an **OR plane** that combines products into m outputs. A transistor is placed at a crosspoint only where a literal appears in a product (AND plane) or a product appears in an output (OR plane).

In MOS, both planes are built as NOR planes (pseudo-NMOS or dynamic). A product of literals equals the NOR of the complemented literals (A·B = NOR(A', B')), so a NOR-NOR structure with inverted inputs and inverted outputs gives AND-OR.

```text
PLA size:  columns = 2n (true and complement inputs) + m (outputs)
           rows    = p (product terms)
           crosspoints = (2n + m) · p;   area ∝ (2n + m) · p
```

Minimizing the number of product terms (and sharing products between outputs) minimizes area. Folding (letting two signals share a column) reduces sparse PLAs further. A **ROM** is the special case with a full, fixed AND plane (a decoder of all 2^n minterms) and a programmable OR plane; a **PAL** has a programmable AND plane and a fixed OR plane.

#### Worked example 2: sizing a PLA

Implement f1 = A·B + A'·C and f2 = A·B + B·C' (n = 3 inputs, m = 2 outputs).

```text
distinct products:  P1 = A·B,  P2 = A'·C,  P3 = B·C'      → p = 3 (A·B is shared)
crosspoints:        (2·3 + 2) · 3 = 24
transistors used:   AND plane: 2 + 2 + 2 = 6 literals
                    OR plane:  f1 ← P1, P2;  f2 ← P1, P3    = 4
                    total 10 of 24 crosspoints occupied
```

Without sharing P1, the PLA would need 4 rows (32 crosspoints). In NOR-NOR form the P1 row is driven low by transistors on the A' and B' columns, so it is high only when A = B = 1.

### Field-programmable gate arrays (FPGAs)

An FPGA is a completely pre-fabricated chip whose function is set after manufacture by programming switches. It contains:

- **logic blocks**: look-up tables (a k-input LUT is a 2^k-bit memory addressed by the inputs, so it can implement any of the 2^(2^k) functions of k inputs; k = 4 gives 16 bits and 65 536 functions), or multiplexer-based blocks, plus flip-flops;
- **programmable interconnect**: wire segments joined by programmable switches (pass transistors or antifuses) in switch boxes and connection boxes;
- **programmable I/O blocks**.

**Programming technologies**: SRAM cells controlling pass transistors and multiplexers (reprogrammable, volatile: configuration is loaded at power-up; large switches with significant resistance); **antifuses** (one-time programmable links that are normally open and are made conductive by a programming voltage; small and low-resistance); EPROM/EEPROM transistors (non-volatile, reprogrammable; used in CPLDs). The interconnect switches dominate delay and area, so an FPGA is several times larger and slower than a gate array for the same logic, but has zero NRE and instant turnaround.

LUT counting example: a 16-input AND needs a tree of 4-input LUTs: four LUTs for the first level and one to combine them, 5 LUTs and two levels of logic delay (plus the programmable wiring between them, often the larger delay).

## Interfaces and hierarchy

Hold module timing, reset, width, ordering, and ownership contracts stable. A naming-only hierarchy does not constrain cross-boundary wire or power loads; budget those explicitly.

Four structuring principles make large designs tractable in every style:

- **Hierarchy**: divide the design recursively into modules small enough to design and verify independently.
- **Regularity**: design a few cells and reuse them many times (bit-slices, memory cells, standard cells); one verified cell verifies all its instances.
- **Modularity**: give each module a well-defined interface (function, timing, loading, power) so that it can be designed and replaced independently.
- **Locality**: keep connections short and local; keep critical paths inside modules; register signals at module boundaries so that each module's timing is self-contained.

**Floorplanning** applies these physically: estimate each block's area and aspect ratio, place blocks so that heavily connected blocks are adjacent, plan the power grid (wide rails sized for peak current and IR drop), the clock distribution (Chapter 9) and the I/O pad ring. Interfaces must include physical budgets: the capacitance a block may present on a shared bus, the slope and arrival time of its inputs, and the current it draws.

## Design automation

A flow maps behavior to netlists and geometry, then extracts results for physical checks. The outputs are conditional on design constraints, library corners, and tool configuration, all of which should be versioned.

### The design flow

```text
specification
   │  high-level (behavioral) synthesis: scheduling, allocation, binding
register-transfer description (HDL: VHDL / Verilog)
   │  logic synthesis: optimization + technology mapping to a cell library
gate-level netlist
   │  physical design: partitioning, floorplanning, placement, routing
layout (mask geometry)
   │  extraction, DRC, LVS, timing and power re-verification
tape-out → fabrication → test
```

Verification accompanies every arrow, and failures send the design back one or more steps.

### High-level synthesis

From an algorithmic description (a data-flow graph of operations), high-level synthesis decides **scheduling** (which clock step each operation executes in), **allocation** (how many of each hardware unit: adders, multipliers, registers) and **binding** (which unit executes which operation, which register holds which value). Fewer units mean less area but more clock steps: the classic area-time trade-off.

#### Worked example 3: scheduling under resource constraints

Compute y = a·b + c·d + e·f with single-cycle multipliers and adders. Operations: m1 = a·b, m2 = c·d, m3 = e·f, s1 = m1 + m2, s2 = s1 + m3.

```text
ASAP (unlimited units):   step 1: m1, m2, m3    step 2: s1    step 3: s2
                          → 3 steps, needs 3 multipliers and 1 adder

1 multiplier, 1 adder:    step 1: m1   step 2: m2   step 3: m3, s1   step 4: s2
                          → 4 steps

2 multipliers, 1 adder:   step 1: m1, m2   step 2: m3, s1   step 3: s2
                          → 3 steps
```

The ALAP (as-late-as-possible) schedule puts m3 in step 2, so m3 has mobility (slack) of one step; exploiting that slack is what lets 2 multipliers reach the same 3-step latency as 3 multipliers. Binding then assigns, for example, multiplier 1 to m1 and m3 and multiplier 2 to m2, and registers hold m1, m2, m3 and s1 between steps.

### Logic synthesis

- **Two-level minimization** finds a minimum sum-of-products cover (Karnaugh maps by hand; Quine–McCluskey exactly; heuristic tools such as Espresso for large functions). It is the right model for PLAs.
- **Multilevel optimization** restructures logic by factoring, extracting common subexpressions and eliminating nodes, using literal count as a proxy for area. Example: f = a·b + a·c + a·d (6 literals) factors to a·(b + c + d) (4 literals). As a static CMOS complex gate followed by an inverter, the first needs 2·6 + 2 = 14 transistors and the second 2·4 + 2 = 10.
- **Technology mapping** covers the optimized logic network with cells from the target library, minimizing area subject to delay constraints. A standard method decomposes the network into a forest of trees of base gates (for example 2-input NANDs and inverters) and finds an optimal cover of each tree by dynamic programming over library patterns (tree covering).
- **Timing-driven optimization** then resizes gates, buffers high fan-out nets and restructures critical paths.

### Physical design

- **Partitioning**: split the netlist into parts with few connections between them (for example min-cut heuristics such as Kernighan–Lin).
- **Floorplanning and placement**: position blocks and cells to minimize estimated wire length and meet timing; methods include min-cut placement, simulated annealing and analytical (force-directed) placement.
- **Global routing**: assign each net to a sequence of channels or regions, balancing congestion.
- **Detailed routing**: assign exact tracks and vias; channel routers (for example the left-edge algorithm) for channels; maze routers (Lee's algorithm: breadth-first wave expansion on a grid, which finds a shortest path if one exists) for general areas.
- **Compaction**: squeeze a symbolic or loosely drawn layout to minimum size subject to the design rules.

### CAD tools in a 1990s flow

Schematic capture and HDL editors; HDL and logic simulators; synthesis tools; module generators; placement and routing tools; layout editors; design-rule checker (DRC); electrical-rule checker (ERC); layout-versus-schematic (LVS); circuit extractor (parasitic resistance and capacitance); circuit simulator (SPICE); switch-level and timing simulators; static timing analyzer; test-pattern generator and fault simulator. Each tool's result is only as good as the models, libraries and constraints it was given.

## Verification and test

Simulate behavior, compare reference and implementation, check physical rules and timing, and screen fabricated devices. Record the fault and coverage models; observability limitations mean a passing fixture is not proof of correctness.

**Verification** asks "did we design what we meant?"; **test** asks "did the factory build what we designed?". They use different tools and different fault models.

### Simulation levels

| Level | Models | Typical use | Speed / accuracy |
|---|---|---|---|
| Behavioral / functional | algorithms, no timing or cycle-level timing | architecture, algorithm checks | fastest, least detail |
| Register-transfer | registers and operations per clock cycle | RTL verification | very fast |
| Gate (logic) | gates with nominal or unit delays; event-driven | netlist verification | fast |
| Switch-level | transistors as switches with strengths, nodes with charge | MOS-specific effects (charge sharing, ratioed logic) | medium |
| Timing (relaxation-based) | simplified transistor models | large circuits with analog-ish detail | medium–slow |
| Circuit (SPICE) | full nonlinear device models; Newton–Raphson plus numerical integration | critical cells, I/O, memories | slow, accurate |
| Device | semiconductor equations | transistor design | slowest |

**Event-driven simulation** evaluates a gate only when one of its inputs changes, so cost scales with activity rather than circuit size. A simulation proves correctness only for the vectors applied.

**Static timing analysis** computes the latest (and earliest) arrival time at every node by traversing the netlist graph with cell and wire delays, without vectors, and compares them with the clock constraints. It covers all paths, but it can report **false paths** that no input sequence can sensitize, and it depends on accurate extracted capacitances.

**Formal verification**: **equivalence checking** proves that two descriptions (for example RTL and the synthesized netlist) compute the same function for all inputs; **model checking** proves properties of a state machine. Neither says anything about timing, layout rules or manufacturing defects.

**Physical verification**: DRC (geometry obeys design rules), ERC (no floating gates, no shorted supplies, correct well connections), LVS (the extracted layout netlist matches the schematic), and extraction followed by back-annotated timing and power simulation.

### Manufacturing test

**Defects** (shorts, opens, missing contacts, oxide pinholes) are physical. Test generation uses an abstract **fault model**, most commonly the **single stuck-at model**: one node is permanently stuck at 0 or 1. A circuit with N nodes has 2N single stuck-at faults. Other models: bridging faults, stuck-open faults (which can make static CMOS sequential), delay faults; **IDDQ testing** (measuring quiescent supply current, which should be near zero in static CMOS) catches many bridging defects.

To test a fault, a vector must **control** the faulty node to the opposite of its stuck value (activation, or excitation) and **observe** the difference at an output (propagation, or sensitization): every gate on the path needs its other inputs at non-controlling values (1 for AND/NAND, 0 for OR/NOR). **Controllability** and **observability** measure how hard this is for each node; deep sequential logic has poor values for both.

**Fault coverage** T = detected faults ÷ total faults, found by fault simulation. A widely used model relates coverage, yield Y and the **defect level** DL (fraction of shipped parts that are bad):

```text
DL = 1 − Y^(1 − T)
```

#### Worked example 4: generating tests and measuring coverage

Circuit: N = A·B, Z = N + C. Nodes A, B, C, N, Z give 10 single stuck-at faults.

```text
N stuck-at-0:  need N = 1 → A = B = 1; propagate through OR → C = 0.   Test ABC = 110
               good Z = 1, faulty Z = 0
A stuck-at-1:  need A = 0; propagate through AND → B = 1; through OR → C = 0.  Test 010
               good Z = 0, faulty Z = 1
```

Fault simulation of the set {110, 010, 100}: 110 detects A/0, B/0, N/0, Z/0; 010 detects A/1, C/1, N/1, Z/1; 100 detects B/1, C/1, N/1, Z/1. That is 9 of 10 faults (T = 90 %); C stuck-at-0 is missed because C is never 1 in the set. Adding 001 (good Z = 1, faulty Z = 0) gives 10/10. Four vectors replace the 8 of an exhaustive test; for a 32-input block an exhaustive test at 100 MHz would take 2^32/1e8 = 43 s, and for 64 inputs about 5900 years, which is why targeted test generation is needed. (Coverage verified with a small fault simulator.)

Defect level: with Y = 50 % and T = 95 %, DL = 1 − 0.5^0.05 = 3.4 % (34 000 defective parts per million shipped). Raising T to 99 % gives 0.69 %. Reaching 100 ppm at Y = 50 % requires T = 1 − ln(1 − 1e-4)/ln 0.5 = 99.986 %.

### Design for testability (DFT)

- **Ad hoc**: add test points (extra inputs to control nodes, extra outputs to observe them), partition large blocks, provide reset for all state, avoid asynchronous logic and redundant (untestable) logic.
- **Scan design**: every flip-flop gets a multiplexer at its input so that, in test mode, all flip-flops form a shift register (scan chain). Test procedure: shift a vector in through the chain, apply one functional clock to capture the combinational logic's response in the flip-flops, shift the response out (while shifting the next vector in). This turns sequential test generation into combinational test generation, at the cost of a mux per flip-flop (area and a small delay) and extra pins.
- **Built-in self-test (BIST)**: on-chip pattern generation, usually a **linear-feedback shift register (LFSR)** that cycles through 2^n − 1 pseudo-random states, and response compaction in a **multiple-input signature register (MISR)**; only the final signature is compared with the expected one. The probability that a faulty response compacts to the correct n-bit signature (aliasing) is about 2^(−n). BIST suits memories and datapaths and allows at-speed testing.
- **Boundary scan** (IEEE 1149.1, "JTAG", standardized in 1990): a scan cell at each I/O pin, chained and controlled through a test access port (TDI, TDO, TMS, TCK, optional TRST), so that board interconnect between chips can be tested and chips' pins controlled without physical probes.

#### Worked example 5: scan test time and an LFSR

A chip has 5000 scan flip-flops and needs 2000 test vectors, with a 20 MHz scan clock. Each vector needs 5000 shift cycles (overlapped with shifting out the previous response) plus 1 capture cycle, and the last response needs 5000 more shift cycles:

```text
one chain:     2000 · (5000 + 1) + 5000 = 10 007 000 cycles  → 10.0e6 / 20e6 = 0.50 s
four chains:   2000 · (1250 + 1) + 1250 =  2 503 250 cycles  → 0.125 s
```

Splitting the chain divides test time (and tester cost) almost proportionally, at the cost of extra scan pins.

A 3-bit LFSR: flip-flops Q1 → Q2 → Q3 in a shift chain, with Q1_next = Q2 XOR Q3. Starting from Q1Q2Q3 = 100 the states are 100, 010, 101, 110, 111, 011, 001, then back to 100: all 7 = 2³ − 1 non-zero states (a maximal-length sequence). The all-zero state maps to itself and must be avoided at initialization.

## Choosing where to spend effort

High-volume, high-energy paths may justify specialized implementation. Use total engineering, mask, die, package, yield, and schedule costs rather than raw cell area when comparing options.

### The cost model

Combine Chapter 1's cost equations with the style-dependent NRE and die area:

```text
cost per part = NRE / volume + (die cost + package + test) / final test yield
die cost      = wafer cost / (dies per wafer · die yield)
dies per wafer ≈ π(d/2)²/A − π·d/√(2A);   die yield = (1 + D·A/α)^(−α)
break-even volume between styles 1 and 2:  V* = (NRE_2 − NRE_1) / (unit_1 − unit_2)
```

NRE includes engineering time (largest for custom), masks (none for FPGAs, a few for gate arrays, a full set otherwise), CAD tools and prototypes. Unit cost grows with die area through both dies per wafer and yield, so a less dense style pays twice.

#### Worked example 6: which style at which volume?

Assumptions (illustrative): 15 cm wafers at $1500, D = 0.8 cm⁻², α = 3; package plus test $4 per part (final test yield taken as 100 % for simplicity). The same function needs 0.6 cm² in full custom, 0.9 cm² in standard cells and 1.3 cm² on a gate array; an FPGA that holds it costs $60 per part with no NRE.

```text
Style           NRE       area   dies/wafer  yield   die cost  unit cost
Full custom     $1.5M     0.6    251.5       0.641   $9.31     $13.31
Standard cell   $500k     0.9    161.2       0.524   $17.74    $21.74
Gate array      $200k     1.3    106.7       0.409   $34.33    $38.33
FPGA            $0        —      —           —       —         $60.00

Cost per part at volume V = NRE/V + unit cost:
V          Full custom   Std cell   Gate array   FPGA
1 000      $1513         $522       $238         $60    ← FPGA
10 000     $163          $71.7      $58.3        $60    ← gate array (narrowly)
100 000    $28.3         $26.7      $40.3        $60    ← standard cell
1 000 000  $14.8         $22.2      $38.5        $60    ← full custom

Break-even volumes:
  FPGA ↔ gate array:      200 000 / (60 − 38.33)       ≈   9 200
  gate array ↔ std cell:  300 000 / (38.33 − 21.74)    ≈  18 100
  std cell ↔ full custom: 1 000 000 / (21.74 − 13.31)  ≈ 119 000
```

(All figures computed with the Chapter 1 formulas in a short script.) The general shape is robust even though the inputs are invented: programmable logic wins at low volume, array-based and cell-based styles in the middle, custom at very high volume. Two things the table does not show can override it: **time to market** (an FPGA ships months earlier, which can be worth more than any unit-cost saving) and **performance or power** requirements that only a denser style meets. The paired lab computes the same kind of break-even (at 20 000 units for its synthetic numbers).

A common compromise is mixed: standard cells for control logic, generators for memories and datapaths, and full custom only for the few blocks that set the clock rate or dominate power.

## Common mistakes / exam traps

- Saying gate arrays need no custom masks: they need the interconnect masks (contacts, metal, vias). FPGAs need none.
- Confusing a gate array (pre-diffused, mask-programmed) with an FPGA (pre-wired, field-programmed), or a PLA (programmable AND and OR planes) with a PAL (fixed OR plane) or a ROM (fixed full AND plane).
- Counting PLA columns as n instead of 2n (each input needs true and complement), or forgetting to share product terms between outputs.
- Comparing styles by NRE alone or by die cost alone; the decision depends on volume (and on schedule). Forgetting that larger area also lowers yield.
- Treating simulation, equivalence checking or static timing analysis as proof of everything: each checks one property (function for the vectors applied, function for all inputs, timing of the extracted netlist) and none checks manufacturing defects.
- Confusing verification (design errors) with test (fabrication defects), or fault coverage with yield.
- Forgetting the capture cycle and the final shift-out in scan test time, or forgetting that an LFSR never visits the all-zero state.
- Ignoring that unused gate-array transistors and FPGA switches still cost area, delay and (for SRAM FPGAs) configuration bits.
- Treating a cell's characterized delay as valid outside its characterized load, slope, voltage and temperature range.

## Summary / cheat sheet

```text
Styles      custom: all masks, best density, highest NRE
            standard cells: all masks, library cells in rows + channels
            compiled cells: generators for RAM/ROM/PLA/datapath
            gate array / sea-of-gates: only contact+metal+via masks; utilization < 100 %
            FPGA: no masks; LUT (k inputs = 2^k bits) + programmable routing
                  (SRAM / antifuse / EPROM-EEPROM switches)
PLA         crosspoints = (2n + m)·p;  NOR-NOR realizes AND-OR
Std cells   t_p = t_intrinsic + R_drive·C_load;  area = cells + channels
Principles  hierarchy, regularity, modularity, locality
Synthesis   high-level: schedule / allocate / bind (area ↔ steps)
            logic: 2-level (SOP), multilevel (factoring, literal count), tech mapping (tree covering)
Physical    partition → floorplan → place → global route → detailed route → (compact)
Verify      behavioral > RTL > gate > switch > timing > circuit > device (fast → accurate)
            STA (all paths, false paths possible); equivalence checking; DRC, ERC, LVS, extraction
Test        stuck-at: activate + propagate (non-controlling side inputs)
            T = detected/total;  DL = 1 − Y^(1−T)
            scan cycles ≈ vectors·(chain length + 1) + chain length
            LFSR: 2^n − 1 states;  MISR aliasing ≈ 2^(−n);  JTAG: TDI TDO TMS TCK (TRST)
Cost        cost/part = NRE/V + unit;  V* = ΔNRE / Δunit
```

## Practice problems

**1.** For each style, state which masks are customized for a new design and how long it takes after the design is finished to get working parts: full custom, standard cells, sea-of-gates, antifuse FPGA, SRAM FPGA.

**Solution.** Full custom and standard cells: the complete mask set; parts in months (full fabrication). Sea-of-gates: only the contact, metal and via masks (wafers are pre-processed through the transistors); parts in weeks. Antifuse FPGA: no masks; programmed once in a programmer in minutes, cannot be changed. SRAM FPGA: no masks; configuration loaded at every power-up in milliseconds, reprogrammable without limit.

**2.** A gate-array implementation has NRE $150 000 and unit cost $9; a standard-cell version has NRE $400 000 and unit cost $5. (a) Find the break-even volume. (b) At 40 000 parts, which is cheaper and by how much per part?

**Solution.** (a) Break-even volume = (400 000 − 150 000)/(9 − 5) = 62 500 parts. (b) Gate array: 150 000/40 000 + 9 = $12.75; standard cells: 400 000/40 000 + 5 = $15.00. The gate array is $2.25 per part cheaper.

**3.** Size a PLA for f1 = A·B·C + A'·D, f2 = A'·D + B·C', f3 = A·B·C + B·C'. Give p, the number of crosspoints and the number of occupied crosspoints.

**Solution.** Products: A·B·C, A'·D, B·C': p = 3 (each is shared by two outputs). Inputs n = 4 (A, B, C, D), outputs m = 3: crosspoints = (2·4 + 3)·3 = 33. Occupied: AND plane 3 + 2 + 2 = 7; OR plane 2 + 2 + 2 = 6; total 13.

**4.** Schedule z = (a + b)·(c + d) + e·f (single-cycle units) (a) with unlimited units, (b) with one adder and one multiplier. Give the number of steps and the schedule.

**Solution.** Operations: s1 = a + b, s2 = c + d, m1 = s1·s2, m2 = e·f, s3 = m1 + m2. (a) Step 1: s1, s2, m2; step 2: m1; step 3: s3. Three steps, using 2 adders and 1 multiplier at most (step 1 needs two additions and one multiplication). (b) Step 1: s1 and m2 (one adder, one multiplier); step 2: s2; step 3: m1; step 4: s3. Four steps. m2 is scheduled early because it has slack and only the multiplier is free in step 1.

**5.** For Z = NAND(OR(A, B), C), find a test vector for (a) A stuck-at-0 and (b) the OR output stuck-at-1. Give good and faulty outputs.

**Solution.** (a) Activate: A = 1. Propagate through the OR: B = 0 (non-controlling for OR). Through the NAND: C = 1. Vector ABC = 101: good OR = 1, Z = 0; faulty OR = 0, Z = 1. (b) Activate: OR output must be 0 in the good circuit, so A = B = 0; propagate with C = 1. Vector 001: good Z = NAND(0, 1) = 1; faulty Z = NAND(1, 1) = 0.

**6.** A product's yield is 70 %. (a) What defect level results from 98 % fault coverage? (b) What coverage is needed for 500 defective parts per million?

**Solution.** (a) DL = 1 − 0.7^0.02 = 1 − e^(0.02·ln 0.7) = 1 − e^(−0.00713) = 0.71 %, i.e. about 7100 ppm. (b) Need 0.7^(1−T) = 1 − 5e-4, so 1 − T = ln(0.9995)/ln(0.7) = 0.0005/0.3567 = 0.0014, T = 99.86 %.

**7.** A design has 12 000 scan flip-flops split into 8 equal chains, 3000 vectors and a 25 MHz scan clock. Find the test time. How long would one chain take?

**Solution.** Chain length 1500: cycles = 3000 · (1500 + 1) + 1500 = 4 504 500, time = 4 504 500/25e6 = 0.180 s. One chain: 3000 · 12 001 + 12 000 = 36 015 000 cycles = 1.44 s, eight times longer.

**8.** (a) How many configuration bits does a 4-input LUT need, and how many distinct functions can it realize? (b) How many 4-input LUTs and logic levels does a 12-input AND need? (c) Why is an FPGA implementation of the same logic usually slower than a gate-array implementation?

**Solution.** (a) 2^4 = 16 bits; 2^16 = 65 536 functions. (b) Three LUTs combine 4 inputs each, and one more LUT ANDs their three outputs: 4 LUTs, 2 levels. (c) Signals pass through programmable switches (pass transistors or multiplexers controlled by SRAM, or antifuses) whose resistance and capacitance add to every connection, and the logic is forced into fixed-size blocks; a gate array connects its transistors with dedicated metal.

**9.** A standard-cell block has 25 000 cells of average width 10 µm and height 45 µm in 50 rows; each of the 51 channels needs 12 tracks at a 2.4 µm pitch. Estimate the block area and the fraction occupied by cells. What happens with over-the-cell routing that removes the channels?

**Solution.** Row length = 25 000 · 10/50 = 5000 µm. Channel height = 12 · 2.4 = 28.8 µm. Height = 50 · 45 + 51 · 28.8 = 2250 + 1469 = 3719 µm. Area = 5000 · 3719 µm² = 18.6 mm². Cells: 25 000 · 10 · 45 µm² = 11.25 mm², i.e. 60 %. Removing the channels would shrink the block to the 11.25 mm² of the cells (in practice somewhat more, because over-cell routing can need slightly wider cells or extra spacing).

## Check yourself

When does gate-level Boolean equivalence still leave work? Always: it cannot establish routed timing, physical-rule compliance, power integrity, or defect screening by itself.

## Paired lab

Find a design-cost break-even volume. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/11-methodology.py)
- [Rust](../examples/rust/11-methodology.rs)
