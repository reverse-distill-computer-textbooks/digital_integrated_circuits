# 9. Timing Issues in Digital Circuits

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Classify an interface as synchronous, mesochronous, plesiochronous or asynchronous and name the circuit that handles each case.
- Derive the setup (maximum-delay) and hold (minimum-delay) constraints of a register-to-register path including signed clock skew and jitter, and evaluate them numerically for positive and negative skew.
- Explain where skew and jitter come from, and compare H-trees, buffered trees and clock grids for distributing a clock.
- Analyse two-phase latch-based clocking, including time borrowing and the role of the non-overlap interval.
- Describe self-timed design: two- and four-phase handshakes, bundled data versus dual-rail coding, completion detection, and the Muller C-element (truth table and transistor circuit).
- Model metastability, compute the MTBF of a synchronizer and size it, and explain how an arbiter works.
- Draw the block diagrams of a PLL and a DLL and explain their loop behaviour at the level of lock, bandwidth and stability.

## Classifying digital systems by timing

Every transfer between two blocks rests on an assumption about how the sender's and the receiver's notions of time relate. A useful classification compares the two clocks (or notes that there are none):

| Class | Frequencies | Phase relation | Typical remedy at the boundary |
|---|---|---|---|
| Synchronous | identical (same source) | fixed and known (skew is bounded and accounted for at design time) | nothing beyond meeting setup and hold |
| Mesochronous | identical | constant but unknown (e.g. a long cable, or a separate clock-tree branch) | a variable delay or phase-selection circuit that aligns data to the local clock once and then stays put |
| Plesiochronous | nominally equal, slightly different (separate crystals, ±ppm) | drifts slowly through all values | an elastic buffer (FIFO) that occasionally drops or repeats a word ("slip"), or protocol-level stuffing |
| Asynchronous | unrelated, or no clock at all | arbitrary at every transfer | a synchronizer (if the receiver has a clock) or a handshake protocol (self-timed design) |

Why the remedy grows heavier down the table: in a mesochronous link the phase offset never changes, so one calibration is enough. In a plesiochronous link the offset sweeps slowly through a full cycle, so at some moment data would land inside the receiver's setup/hold window whatever fixed delay was chosen; a FIFO absorbs the drift and a slip happens at a predictable, low rate. In a truly asynchronous link every transfer may violate the window, so either metastability is accepted and made improbable (synchronizers), or the clock is abolished and replaced by explicit request/acknowledge events.

Slip-rate example: two 100 MHz oscillators each specified to ±100 ppm can differ by up to 200 ppm, i.e. by 100 MHz × 200·10⁻⁶ = 20 kHz. The phase slides through a full cycle every 1/(20 kHz) = 50 µs, so in the worst case the elastic buffer must slip one word that often.

## Clocking and timing budgets

### Register timing parameters

For an edge-triggered register (flip-flop):

- t_cq: clock-to-Q delay; maximum value t_cq,max and minimum ("contamination") value t_cq,cd.
- t_su: setup time, how long before the capturing edge D must be stable.
- t_hold: hold time, how long after the capturing edge D must stay stable.

For the combinational logic between registers: t_logic,max (longest path, propagation delay) and t_logic,cd (shortest path, contamination delay: the earliest instant at which the output can begin to change).

### Skew and jitter: definitions

- **Clock skew** δ between a launching register R1 and a capturing register R2 is the spatial difference in arrival time of the *same* clock edge: δ = t_clk2 − t_clk1. It comes from the distribution network and is (largely) constant from cycle to cycle.
- **Positive skew** (δ > 0): the capturing register receives the edge later, i.e. the clock travels in the same direction as the data. **Negative skew** (δ < 0): the clock is routed against the data flow.
- **Clock jitter** is the temporal variation of the edge at one point from cycle to cycle (or relative to an ideal clock). With t_jitter the maximum deviation of one edge from its ideal position, a single period can shrink by 2·t_jitter in the worst case (launching edge t_jitter late, capturing edge t_jitter early).

Skew is static and can be compensated by design; jitter can only be budgeted.

### Deriving the setup (maximum-delay) constraint

Take R1 → logic → R2 and place the launching edge at t = 0 at R1. The next (capturing) edge reaches R2 at T + δ.

```text
data leaves R1:          t = t_cq,max
data settles at D2:      t = t_cq,max + t_logic,max
must be stable by:       t = T + δ − t_su
=> t_cq,max + t_logic,max ≤ T + δ − t_su
=> T ≥ t_cq,max + t_logic,max + t_su − δ                      (setup)
```

With jitter the worst case removes 2·t_jitter from the available time:

```text
T ≥ t_cq,max + t_logic,max + t_su − δ + 2·t_jitter
```

Positive skew *lowers* the minimum period (the capture edge comes late, giving the data more time); negative skew raises it.

### Deriving the hold (minimum-delay) constraint

The danger now comes from the *same* edge: at t = 0 R1 launches new data, while R2 must keep the old data until its own copy of that edge (at t = δ) plus t_hold.

```text
earliest new data at D2:   t = t_cq,cd + t_logic,cd
R2 needs old data until:   t = δ + t_hold
=> t_cq,cd + t_logic,cd ≥ t_hold + δ                           (hold)
=> δ ≤ t_cq,cd + t_logic,cd − t_hold
```

T does not appear: a hold violation cannot be fixed by slowing the clock. Positive skew makes hold *harder*; negative skew makes it easier. If the edges at R1 and R2 can jitter independently (e.g. noise on separate local buffers), a conservative budget adds 2·t_jitter to the right-hand side too; jitter of the common source cancels in the hold check because both registers see the same source edge.

### Worked example 1: setup and hold for positive and negative skew

Register: t_cq,max = 0.3 ns, t_cq,cd = 0.2 ns, t_su = 0.2 ns, t_hold = 0.1 ns. Logic: t_logic,max = 3.5 ns, t_logic,cd = 0.2 ns.

Zero-skew period: T_min = 0.3 + 3.5 + 0.2 = 4.0 ns. Hold margin = (t_cq,cd + t_logic,cd) − (t_hold + δ) = 0.4 − 0.1 − δ = 0.3 ns − δ.

| Skew δ | T_min = 4.0 − δ | f_max | Hold margin 0.3 − δ |
|---|---|---|---|
| 0 | 4.00 ns | 250 MHz | +0.30 ns |
| +0.25 ns | 3.75 ns | 266.7 MHz | +0.05 ns |
| −0.25 ns | 4.25 ns | 235.3 MHz | +0.55 ns |
| +0.40 ns | 3.60 ns | 277.8 MHz | **−0.10 ns (fails)** |

Routing the clock with the data buys speed but eats hold margin; at δ = +0.4 ns the circuit fails at *every* frequency. Fixes: add at least 0.1 ns of delay (buffers) to the short path, or reduce δ.

Now add t_jitter = 0.05 ns to both checks: at δ = 0, T_min = 4.0 + 0.1 = 4.1 ns and the hold margin is 0.3 − 0.1 = 0.2 ns; at δ = +0.25 ns, T_min = 3.85 ns and the hold margin is 0.05 − 0.1 = −0.05 ns, a violation the skew-only analysis missed.

### Skew in loops: you cannot win twice

Two registers R1 and R2 with logic both ways: R1 → R2 with total delay d₁₂ and R2 → R1 with d₂₁ (each including t_cq and t_su). With δ = t_clk2 − t_clk1 the forward path sees +δ and the return path −δ:

```text
T ≥ d12 − δ   and   T ≥ d21 + δ   =>   2T ≥ d12 + d21
```

Skew can move slack from one path to the other but never shortens the total around a feedback loop. Because real circuits are full of loops (state machines, accumulators), designers usually aim for *zero* skew; routing the clock against the data (negative skew) is a safe-but-slow option that only makes sense for feed-forward pipelines.

### Latch-based clocking and time borrowing

A latch is transparent during one phase of its clock and opaque during the other. The classic scheme uses two non-overlapping clocks φ1 and φ2 (latch circuits in Chapter 6): L1 latches are transparent while φ1 is high, L2 latches while φ2 is high, and logic sits between alternating latches.

```text
φ1:  ‾‾‾‾‾‾\______________/‾‾‾‾‾‾\______
φ2:  ________/‾‾‾‾‾‾\__________/‾‾‾‾‾‾\
             <-> non-overlap t_no
... L1 (φ1) -> logic A -> L2 (φ2) -> logic B -> L1 (φ1) ...
```

**Time borrowing.** If logic A is slow, its result may reach L2 *after* L2 has opened; it simply flows through the transparent latch (D-to-Q delay t_dq), and the late departure is taken out of logic B's half-cycle. The hard limits are:

- at every latch, data must arrive no later than its closing edge minus t_su;
- over every full cycle, t_dq + t_A + t_dq + t_B ≤ T (when the data passes through both latches while they are transparent).

Edge-triggered design forces each stage into its own slot; latch-based design only requires the *sum* to fit, which absorbs imbalance between stages and hides some skew and jitter (an edge arriving a little late at a latch that is already transparent does not delay the data).

**Hold in two-phase clocking.** When φ1 rises, L1 launches new data; the following L2 must already be closed. φ2 fell t_no before φ1 rose, so:

```text
t_cq,cd(L1) + t_logic,cd ≥ t_hold(L2) − t_no   (minus any skew between the φ1 and φ2 edges)
```

The non-overlap interval is race protection bought with cycle time. Single-phase schemes that use a clock and its complement have no such margin (skew between φ and φ̄ creates overlap), which is why the C²MOS and TSPC registers of Chapter 6 need careful edge-rate and skew control.

### Worked example 2: time borrowing

T = 10 ns, φ1 high during [0, 5), φ2 high during [5, 10) (non-overlap neglected), latch t_dq = t_cq = 0.3 ns, t_su = 0.2 ns. Logic A = 6 ns, logic B = 3 ns.

- Edge-triggered with a register every half-cycle: each stage gets 5 − 0.3 − 0.2 = 4.5 ns; logic A (6 ns) fails.
- Latch-based: data leaves L1 at 0.3 ns and reaches L2 at 6.3 ns. L2 is transparent from 5 to 10 ns with setup deadline 10 − 0.2 = 9.8 ns, so it passes, having borrowed 6.3 − 5 = 1.3 ns from the second half. Q2 = 6.6 ns; logic B finishes at 9.6 ns, before L1 reopens at 10 ns.
- Cycle-sum check: 0.3 + 6 + 0.3 + 3 = 9.6 ns ≤ 10 ns. ✓
- Largest logic A with this timing: arrival at L2 ≤ 9.8 ns ⇒ t_A ≤ 9.8 − 0.3 = 9.5 ns, provided logic B still fits in the rest of the cycle (t_B ≤ 10 − 0.3 − 0.3 − t_A).

## Clock distribution

### Sources of skew and jitter

| Source | Mostly causes | Comment |
|---|---|---|
| Unequal wire lengths / RC to different leaves | skew (systematic) | removed by balanced (H-tree) routing |
| Unequal loads on branches | skew (systematic) | dummy loads, careful partitioning |
| Process variation of clock buffers (V_T, L_eff, t_ox) and of wire width/thickness | skew (random) | cannot be designed away; fewer buffer levels and larger devices reduce it |
| Temperature gradients across the die | skew (slowly varying) | hot spots slow nearby buffers |
| Supply noise on clock buffers (IR drop, L·di/dt) | jitter and skew | the dominant on-chip jitter source; decoupling and clean supplies help |
| Capacitive coupling to switching neighbours | jitter | shield clock lines |
| PLL/oscillator phase noise | jitter | set by the generator and the loop bandwidth |

Systematic skew is predictable and can be balanced at design time; random and environmental parts remain and must be budgeted.

### H-trees

An H-tree recursively connects the centre of a square region to the centres of its four quadrants with an "H". Because the structure is self-similar, **every root-to-leaf path has the same length and the same sequence of bends and branch loads**, so ideally the clock arrives at all leaves simultaneously.

Geometry for a square die of side D: level k contains 4^(k−1) H-shapes, each serving a region of side s = D/2^(k−1) with one bar and two legs of length s/2, so each H uses 1.5·s of wire and moves the signal s/2 closer to its leaf. Summing over levels:

```text
leaves after K levels:           4^K
root-to-leaf path length:        D/2 + D/4 + ... = D·(1 − 2^(−K))
total wire after K levels:       Σ 4^(k−1)·1.5·D/2^(k−1) = 1.5·D·(2^K − 1)
```

For D = 10 mm and K = 4: 256 leaves, path length 9.375 mm, total wire 225 mm. Wire grows roughly in proportion to 2^K, the square root of the number of leaves. Real loads are not uniformly spread, so the last level is usually a local tree or grid, and the tree is buffered at branch points. The X-tree is the diagonal variant.

### Buffered trees

A large unbuffered RC tree has quadratic delay and slow edges at the leaves (slow edges turn supply noise into jitter and cost short-circuit power). Buffers at branch points:

- keep delay roughly linear in distance (the repeater argument of Chapter 8),
- restore sharp edges,
- isolate one branch's load from the others,

at the cost of devices whose random variation becomes skew. A typical structure is a central driver feeding a balanced H-tree of buffered levels that ends in local clock drivers.

### Clock grids (meshes)

Alternatively, one very large driver (or drivers placed around the die) drives a dense metal mesh covering the chip; registers tap the mesh wherever they are. Because the mesh shorts the branches together, local mismatch is averaged out and skew is low and insensitive to load placement. The price is large capacitance (much metal), hence high clock power and an enormous final driver. Early-1990s high-performance microprocessors such as the DEC Alpha family used a single huge final driver feeding a low-resistance clock grid. Hybrids (an H-tree driving several points of a grid) combine balanced delay with grid averaging.

### Clock power

The clock net switches every cycle (activity 1), so P_clk = C_clk·V_DD²·f. Example: 2 nF of total clock load at 3.3 V and 200 MHz dissipates 2·10⁻⁹ × 3.3² × 2·10⁸ = 4.36 W, often a third or more of chip power. Clock gating of idle blocks and keeping grid metal small are the main levers.

### Worked example 3: skew from unequal branches (Elmore estimate)

From a common branch point two clock wires run to registers: branch A is 2.0 mm long, branch B 2.5 mm. Wire: r = 40 Ω/mm, c = 0.2 pF/mm; each branch ends in a 50 fF load. The common upstream part (driver, trunk) adds the same delay to both and cancels out of the skew.

Elmore time constant of a uniform wire of length L ending in C_L, measured from the branch point: τ = r·L·(c·L/2 + C_L).

```text
A: R = 80 Ω,  C_wire = 0.40 pF  ->  τ_A = 80 × (0.20 + 0.05) pF = 20 ps
B: R = 100 Ω, C_wire = 0.50 pF  ->  τ_B = 100 × (0.25 + 0.05) pF = 30 ps
skew estimate ≈ 10 ps
```

A 25 % longer wire produced 50 % more delay because of the L² term, so lengths must be *matched*, not merely similar. Fixes: snake branch A to 2.5 mm, or add a capacitor C_x at the end of A such that 80 Ω × (0.20 pF + 50 fF + C_x) = 30 ps ⇒ C_x = 0.125 pF (equal delay, at the cost of extra clock power).

## Asynchronous handshakes

### Why self-timed design

A synchronous system is clocked for the worst-case path under worst-case conditions, must distribute a skew-controlled clock and pays clock power every cycle. A **self-timed** (asynchronous) system replaces the global clock with local request/acknowledge events: each block announces when its output is valid, so the system runs at the *actual* (data-, temperature- and supply-dependent) speed and idle parts burn no clock power. Costs: completion-detection hardware, handshake overhead, the need for hazard-free control logic, and less mature design tools.

### Handshaking protocols

A sender and receiver share a request line (Req, sender → receiver), an acknowledge line (Ack, receiver → sender) and the data.

**Four-phase (return-to-zero, level signalling):**

```text
1. Sender puts data on the bus, raises Req     (Req ↑)
2. Receiver takes the data, raises Ack         (Ack ↑)
3. Sender lowers Req                           (Req ↓)
4. Receiver lowers Ack                         (Ack ↓)  -> ready for next transfer
```

Four transitions per transfer; the logic responds only to levels and is simple. The return-to-zero half is pure overhead.

**Two-phase (non-return-to-zero, transition signalling):**

```text
1. Sender puts data on the bus, toggles Req    (either edge of Req = "new data")
2. Receiver takes the data, toggles Ack        (either edge of Ack = "done")
```

Two transitions per transfer: faster and lower power on long wires, but every circuit must react to *both* edges, which needs XOR-type or toggle logic.

### Bundled data versus dual-rail coding

- **Bundled data:** ordinary single-rail data plus a Req line delayed by a matched delay element at least as long as the worst-case logic. Small and simple, but it re-introduces a timing assumption: the delay must track the logic over process, voltage and temperature.
- **Dual-rail coding:** each bit travels on two wires (t, f): (0,0) = empty/spacer (no data yet), (1,0) = logic 1, (0,1) = logic 0, (1,1) = illegal. The arrival of valid data is visible in the code itself, so no matched delay is needed (delay-insensitive data transfer).

### Completion detection

With dual-rail coding a bit is complete when either rail is high: done_i = t_i + f_i. The word is complete when *all* bits are done, so the per-bit signals are combined in a C-element tree; the same tree also signals "empty" when all bits have returned to the spacer. For an n-bit word: n two-input ORs plus n − 1 two-input C-elements (fewer with multi-input C-elements).

Differential cascode voltage switch logic (DCVSL, Chapter 4) is naturally dual-rail: during precharge both outputs are low (the spacer); during evaluation exactly one rises, so an OR of the two outputs is a local completion signal.

For bundled data, completion can also be sensed from the supply current of a block falling back to zero; this is slow and analog and is mainly of historical interest.

### The Muller C-element

The C-element is the state-holding gate of self-timed design: its output follows the inputs when they agree and holds its previous value when they disagree.

| A | B | Y (next) |
|---|---|---|
| 0 | 0 | 0 |
| 0 | 1 | Y (hold) |
| 1 | 0 | Y (hold) |
| 1 | 1 | 1 |

Boolean form, with Y the present output: Y⁺ = A·B + A·Y + B·Y, the 3-input majority of A, B and Y. That equation gives a gate-level implementation with feedback.

**Transistor circuit (static, with weak feedback):**

```text
          VDD
           |
         [P_A]   gate = A   (PMOS)
           |
         [P_B]   gate = B   (PMOS)
           |
           X ──────────►[INV]─────┬──► Y
           |    ▲                 |
         [N_B]  └──[weak INV]◄────┘
           |
         [N_A]   gate = A   (NMOS; N_B has gate = B)
           |
          GND
```

With A = B = 1 the series NMOS pull X low, so Y = 1; with A = B = 0 the series PMOS pull X high, so Y = 0; when the inputs differ neither stack conducts and the weak inverter (keeper) holds X. Count: 4 (stacks) + 2 (output inverter) + 2 (weak inverter) = 8 transistors. A dynamic version omits the keeper and stores X on its capacitance (state lost to leakage). A fully static version without a ratioed keeper adds feedback-controlled transistors in parallel with the stacks, implementing the majority equation directly (about 12 transistors).

Example trace from Y = 0: inputs (A,B) = 00, 10, 11, 01, 00, 01, 11, 10, 00 give Y = 0, 0, 1, 1, 0, 0, 1, 1, 0. Y changes only after *both* inputs have changed: the C-element is a rendezvous ("wait for both events").

### Self-timed pipelines

In a self-timed pipeline (the "micropipeline" of the companion literature), each stage's latch is controlled by a C-element whose inputs are the request from stage i−1 and the *inverted* acknowledge from stage i+1. Stage i therefore captures new data only when new data has arrived *and* the next stage has taken the previous item. A chain of C-elements behaves as a FIFO of handshake tokens; throughput is set by the slowest stage plus handshake overhead, not by a global worst case.

## Crossing and arbitration

### Metastability

A latch or flip-flop is bistable: two stable operating points and an unstable equilibrium between them (Chapter 6). If data changes inside the setup/hold aperture, the cross-coupled pair may be left near the unstable point and take an unbounded time to resolve.

Small-signal model of resolution: two identical inverters with transconductance g_m and node capacitance C, cross-coupled. Near balance, with v₁ and v₂ the deviations of the two nodes:

```text
C·dv1/dt = −g_m·v2 ,   C·dv2/dt = −g_m·v1
let v = v1 − v2:   C·dv/dt = g_m·v   =>   v(t) = v(0)·e^(t/τ),   τ = C/g_m
(with inverter output resistance R_o:  τ = R_o·C/(A − 1),  A = g_m·R_o)
```

The difference grows exponentially; reaching a full logic swing from an initial imbalance v(0) takes t = τ·ln(V_swing/v(0)). The initial imbalance is roughly proportional to how far from the critical instant the data changed, so data that changes closer to the clock edge leaves a smaller v(0) and needs longer to resolve.

### Synchronizer failure rate and MTBF

Let the asynchronous data change at average rate f_d (transitions per second) and the synchronizer be clocked at f_c. A transition causes failure if it lands in an effective window whose width shrinks exponentially with the resolution time t_r we allow: window = T₀·e^(−t_r/τ), with T₀ a device constant related to the aperture. The probability that a given transition lands in that window during a clock period T_c = 1/f_c is T₀·e^(−t_r/τ)·f_c, so

```text
failure rate  = f_d · f_c · T₀ · e^(−t_r/τ)
MTBF          = e^(t_r/τ) / (T₀ · f_c · f_d)
required t_r  = τ · ln(MTBF_target · T₀ · f_c · f_d)
```

The exponential dominates everything: each extra τ of waiting multiplies the MTBF by e ≈ 2.72.

### Worked example 4: one versus two flip-flops

f_c = 100 MHz (T = 10 ns), f_d = 1 MHz, τ = 0.3 ns, T₀ = 0.5 ns.

(a) One flip-flop whose output feeds logic that leaves only t_r = 2 ns of slack:

```text
T₀·f_c·f_d = 0.5e-9 × 1e8 × 1e6 = 5e4 s⁻¹
e^(2/0.3) = e^6.667 ≈ 786
MTBF ≈ 786 / 5e4 ≈ 0.016 s      (about 64 failures per second)
```

(b) Add a second flip-flop directly after the first (no logic between): the first now has nearly a full cycle to resolve before the second samples it, adding T − t_cq − t_su ≈ 10 − 0.4 − 0.3 = 9.3 ns, so t_r ≈ 11.3 ns:

```text
e^(11.3/0.3) = e^37.67 ≈ 2.3e16
MTBF ≈ 2.3e16 / 5e4 ≈ 4.6e11 s ≈ 14 000 years
```

(c) Resolution time for a 10-year MTBF (3.16·10⁸ s): t_r = 0.3 × ln(3.16·10⁸ × 5·10⁴) ≈ 9.1 ns.

Lessons: give the synchronizing flop as much undisturbed time as possible (no logic between the two flops), use flops with small τ (high g_m/C), and synchronize each signal in exactly one place.

### Synchronizer cautions

- A synchronizer makes failure *improbable*, never impossible.
- Never synchronize the bits of a multi-bit bus independently: bits may resolve in different cycles, producing a word that never existed. Synchronize one control bit (a handshake request) while the data is held stable, use Gray-coded pointers, or use an asynchronous FIFO.
- A pulse shorter than the receiving clock period can be missed entirely; convert it to a level change (toggle) or use a handshake.

### Arbiters and the mutual-exclusion element

An arbiter grants exactly one of two (or more) asynchronous requests. Its core is a cross-coupled NAND pair (an SR latch) set towards one side or the other by R1 and R2. If both requests arrive almost simultaneously the latch can go metastable, with both internal nodes near mid-rail. A **metastability filter** follows: each grant output is driven by a stage that conducts only when the two latch nodes differ by more than a threshold voltage (for example, the output PMOS for grant 1 has its source on latch node 1 and its gate on latch node 2). While the latch is metastable both grants stay low; when it resolves exactly one grant rises cleanly. An arbiter can take unbounded time but never glitches or grants both. Unlike a synchronizer, which must deliver an answer by a clock deadline, an asynchronous arbiter simply waits: it has no failure rate, only a delay that is unbounded but exponentially unlikely to be long.

## Clock generation

### Phase-locked loop (PLL)

```text
 f_ref ──►[ Phase/frequency ]──►[ Charge ]──►[ Loop  ]──►[ VCO ]──┬──► f_out = N·f_ref
          [  detector (PFD) ]   [  pump  ]   [ filter]           │
                 ▲                                               │
                 └──────────────────[ ÷ N ]◄─────────────────────┘
```

- The **PFD** compares edges of the reference and of the divided VCO output and emits UP or DOWN pulses whose width equals the phase difference; it also responds to frequency differences, so the loop does not lock to a harmonic.
- The **charge pump** turns UP/DOWN pulses into current pulses ±I_cp into the loop filter.
- The **loop filter** (typically a resistor R in series with a capacitor C, plus a small ripple capacitor) integrates the charge into the control voltage.
- The **VCO** produces f = f₀ + K_VCO·V_ctrl. Phase is the integral of frequency, so in the phase domain the VCO is an integrator (transfer function K_VCO/s).
- The **divider** makes the loop settle where f_out/N = f_ref: frequency multiplication.

Loop behaviour basics:

- In lock, the phase error between f_ref and the divided output is (ideally) zero, because the filter capacitor is a second integrator: any constant phase error would keep charging it.
- Two integrators (capacitor and VCO) alone would give a loop on the edge of instability; the series resistor adds a zero that provides damping.
- Linearized model (companion material), K_VCO in rad/s per volt: natural frequency ω_n = √(I_cp·K_VCO/(2π·N·C)); damping ζ = (R/2)·√(I_cp·C·K_VCO/(2π·N)) = R·C·ω_n/2.
- Bandwidth trade-off: a wide loop tracks the reference (and its jitter) and corrects VCO noise quickly; a narrow loop filters reference jitter but lets VCO noise through. Keep ω_n well below the reference frequency (rule of thumb: a factor of 10 or more) so the sampled PFD can be treated as continuous.
- Acquisition takes many reference cycles, the output is not a valid clock until lock, and because the VCO integrates noise, PLL jitter can accumulate over many cycles.

Uses: generating a fast on-chip clock from a slow crystal (multiplication), and de-skewing. Putting the on-chip clock buffer inside the feedback path makes the loop align the *buffered* internal clock with the external reference, cancelling the buffer delay.

### Worked example 5: a PLL design point

Needed: 200 MHz from a 25 MHz reference, so N = 8. Given I_cp = 50 µA, K_VCO = 2π × 100 MHz/V, C = 100 pF, target ζ = 0.707.

```text
ω_n = √(50e-6 × 6.283e8 / (2π × 8 × 100e-12))
    = √(31 416 / 5.027e-9) = √(6.25e12) = 2.5e6 rad/s     (f_n ≈ 398 kHz)
ζ = R·C·ω_n/2  =>  R = 2ζ/(C·ω_n) = 1.414 / (100e-12 × 2.5e6) ≈ 5.66 kΩ
check: ω_ref/ω_n = 2π × 25e6 / 2.5e6 ≈ 63 > 10   ✓ continuous approximation valid
```

### Delay-locked loop (DLL)

```text
 clk_ref ──►[ Voltage-controlled delay line ]──┬──► clk_out (to clock buffer / loads)
     │                                         │
     └──►[ Phase detector ]◄───────────────────┘   (often fed back through the buffer or a replica)
              │
          [ Charge pump ] ──► [ C ] ──► V_ctrl ──► delay line
```

A DLL makes no new frequency: it delays the reference by an adjustable amount until the output edge lines up with a reference edge (total delay = one period, or an integer number of periods). The loop filter is a single capacitor, so the loop is first order:

- unconditionally stable (no PLL-style damping design);
- no jitter accumulation, because there is no oscillator: each output edge is a delayed reference edge (reference jitter, however, passes straight through);
- cannot multiply frequency (without extra edge-combining logic), and has a limited delay range; it must be prevented from locking to the wrong number of periods ("false lock").

Example: 100 MHz reference (10 ns) and an on-chip clock buffer of 3 ns. The DLL sets the delay line to 7 ns, so the buffered clock arrives exactly one period after the reference edge, i.e. aligned with the next one. If the buffer delay varies between 2 and 4 ns over process, voltage and temperature, the line must cover 6 to 8 ns.

## Common mistakes / exam traps

- **Sign of skew.** State your convention. Here δ = t_capture − t_launch; positive δ helps setup and hurts hold. Mixing conventions flips the conclusion.
- **"Just slow the clock."** A hold violation is independent of T; only adding delay to the short path or reducing skew fixes it.
- **Using one delay number for both checks.** Hold uses t_cq,cd and t_logic,cd (fastest values); setup uses maximum values.
- **Counting jitter once.** A period can shrink by 2·t_jitter (two edges).
- **Skew in a loop.** Skew cannot shorten the period of a feedback loop; it only redistributes slack.
- **H-tree ≠ zero skew.** Equal lengths remove systematic skew only; device and environmental variation remain.
- **Grids are not free.** Low skew is bought with capacitance and clock power.
- **Time borrowing does not create time.** Data must still meet the closing edge minus setup, and the cycle sum must fit.
- **Non-overlap protects hold, not setup;** it reduces the time available for logic.
- **Dual-rail (0,0) is the spacer, not logic 0;** (1,1) is illegal.
- **Four-phase vs two-phase:** four transitions versus two per transfer; two-phase logic must respond to both edges.
- **A C-element is not an AND gate:** with inputs 1,0 its output holds; it needs state (keeper or feedback).
- **Synchronizers reduce, never eliminate,** failures; MTBF grows exponentially with resolution time, and logic between synchronizer flops eats that time.
- **Multi-bit buses** must not be synchronized bit by bit.
- **PLL vs DLL:** a PLL can multiply and accumulates jitter; a DLL only delays, is first order and inherently stable.

## Summary / cheat sheet

```text
Skew δ = t_clk(capture) − t_clk(launch); jitter t_j per edge.

Setup:  T ≥ t_cq,max + t_logic,max + t_su − δ + 2·t_j
Hold:   t_cq,cd + t_logic,cd ≥ t_hold + δ   (+ 2·t_j if edges jitter independently)
Loop:   2T ≥ d12 + d21   (skew cannot help a loop)

Two-phase latches: t_dq + t_A + t_dq + t_B ≤ T; arrival ≤ closing edge − t_su
                   hold: t_cq,cd + t_logic,cd ≥ t_hold − t_no

H-tree: 4^K leaves, path D(1 − 2^−K), wire 1.5·D·(2^K − 1)
Elmore, wire + load: τ = r·L·(c·L/2 + C_L)
Clock power: P = C_clk·V_DD²·f

Handshake: 4-phase Req↑ Ack↑ Req↓ Ack↓ ; 2-phase Req toggles, Ack toggles
Dual rail: 00 spacer, 10 = 1, 01 = 0, 11 illegal; done = C-tree of (t_i + f_i)
C-element: Y+ = AB + AY + BY (agree -> copy, disagree -> hold); 8T static with keeper

Metastability: v(t) = v(0)·e^(t/τ), τ = C/g_m
MTBF = e^(t_r/τ)/(T0·f_c·f_d);  t_r = τ·ln(MTBF·T0·f_c·f_d)

PLL: PFD -> charge pump -> R+C filter -> VCO -> ÷N ;  f_out = N·f_ref
     ω_n = √(I_cp·K_VCO/(2πNC)),  ζ = R·C·ω_n/2
DLL: PD -> charge pump -> C -> delay line; delay = k·T; first order; no multiplication

Classes: synchronous / mesochronous (fixed unknown phase) /
         plesiochronous (small frequency offset, FIFO slips) / asynchronous
```

## Practice problems

**P1 (classification).** Classify each interface and name the remedy: (a) two chips clocked from the same board oscillator, but the cable between them adds an unknown, constant 3.7 ns; (b) two network cards, each with its own ±50 ppm crystal at 125 MHz; (c) a push-button input to a clocked controller.

**Solution.** (a) Same frequency, constant unknown phase: mesochronous; calibrate a variable delay or pick a clock phase once. (b) Nominally equal frequencies that differ slightly: plesiochronous; elastic FIFO with occasional slips. The worst-case offset is 100 ppm × 125 MHz = 12.5 kHz, i.e. one slip every 80 µs. (c) Asynchronous: a two-flop synchronizer (plus debouncing, since a mechanical contact bounces).

**P2 (setup/hold with skew and jitter).** t_cq,max = 120 ps, t_cq,cd = 80 ps, t_su = 60 ps, t_hold = 40 ps, t_logic,max = 1.30 ns, t_logic,cd = 50 ps, t_j = 20 ps. Find T_min and the hold margin for δ = +100 ps and δ = −100 ps, budgeting jitter in both checks.

**Solution.** Setup: T_min = 0.12 + 1.30 + 0.06 − δ + 2 × 0.02 = 1.52 ns − δ. δ = +0.1 ns: 1.42 ns (704 MHz); δ = −0.1 ns: 1.62 ns (617 MHz). Hold margin = (0.08 + 0.05) − (0.04 + δ + 0.04) = 0.05 ns − δ. δ = +0.1 ns: −0.05 ns, a violation (add at least 50 ps to the short path); δ = −0.1 ns: +0.15 ns. Positive skew gives the faster clock but breaks hold.

**P3 (legal skew window).** With P2's numbers but no jitter, find the range of δ that works at 700 MHz. Is 1.5 GHz possible with any skew?

**Solution.** Setup without jitter: T ≥ 1.48 ns − δ. Hold: δ ≤ 0.13 − 0.04 = 0.09 ns. At 700 MHz, T = 1.4286 ns, so δ ≥ 1.48 − 1.4286 = 0.051 ns. Legal window: 51 ps ≤ δ ≤ 90 ps (about 39 ps wide). At 1.5 GHz, T = 0.667 ns needs δ ≥ 0.813 ns, which contradicts δ ≤ 0.09 ns: impossible, the path must be re-pipelined.

**P4 (loop).** Registers A and B form a loop: A→B path 4.2 ns, B→A path 2.8 ns (each including t_cq and t_su). What is the minimum period with zero skew? With the best skew, and which skew is it?

**Solution.** Zero skew: T ≥ max(4.2, 2.8) = 4.2 ns. With δ = t_B − t_A: T ≥ 4.2 − δ and T ≥ 2.8 + δ. The optimum makes them equal: δ = 0.7 ns, T = 3.5 ns = (4.2 + 2.8)/2. It cannot go below the loop average, and the deliberate 0.7 ns must still pass the hold check on the A→B path.

**P5 (H-tree and clock power).** A 12 mm square die uses a 3-level metal H-tree with c = 0.2 pF/mm, driving 64 leaves each with 1 pF of local clock load, at 3.3 V and 150 MHz. Find the wire length, root-to-leaf path, total clock capacitance and clock power.

**Solution.** Wire = 1.5·D·(2³ − 1) = 1.5 × 12 × 7 = 126 mm, so C_wire = 126 × 0.2 = 25.2 pF. Path = 12 × (1 − 1/8) = 10.5 mm. Leaf load = 64 × 1 pF = 64 pF, so C_clk = 89.2 pF. P = 89.2·10⁻¹² × 3.3² × 150·10⁶ ≈ 0.146 W.

**P6 (time borrowing).** Two-phase latches, T = 8 ns, each phase transparent for 4 ns (non-overlap neglected), t_dq = t_cq = 0.25 ns, t_su = 0.15 ns, logic A = 5.0 ns, logic B = 2.2 ns. Does it work? How much is borrowed? What is the largest logic B that works in steady state with this logic A?

**Solution.** Data leaves L1 at 0.25 ns and reaches L2 at 5.25 ns. L2 is open from 4 to 8 ns with deadline 8 − 0.15 = 7.85 ns: OK, 1.25 ns borrowed. Q2 = 5.5 ns; logic B ends at 7.7 ns, before L1 reopens at 8 ns. Cycle sum 0.25 + 5 + 0.25 + 2.2 = 7.7 ns ≤ 8 ns ✓. Steady state requires the cycle sum ≤ T: t_B ≤ 8 − 0.25 − 5 − 0.25 = 2.5 ns. A longer B could borrow into the next cycle once, but the lateness would grow every cycle until a setup deadline is missed.

**P7 (C-element).** A C-element starts with Y = 1. Inputs (A,B) take the values 11, 01, 00, 10, 11, 00. Give Y after each step, and explain why a 2-input AND gate cannot replace it in a four-phase pipeline controller.

**Solution.** 11 → 1; 01 → hold 1; 00 → 0; 10 → hold 0; 11 → 1; 00 → 0. Sequence 1, 1, 0, 0, 1, 0. An AND gate would fall to 0 as soon as one input fell (step 2), announcing "reset" before both parties had finished their return-to-zero phase; the C-element waits for agreement in both directions, which is the rendezvous a handshake needs.

**P8 (dual-rail completion).** An 8-bit dual-rail bus feeds a completion detector built from 2-input ORs and 2-input C-elements. How many of each? What does the detector do during the spacer, and what does (1,1) on a bit mean?

**Solution.** 8 ORs (one per bit) and a binary tree of 8 − 1 = 7 two-input C-elements. It goes to 1 only when all bits carry valid data, and back to 0 only when *all* bits have returned to the spacer (0,0), which signals "empty". (1,1) is an illegal code word: a logic error or glitch in the sender.

**P9 (synchronizer sizing).** f_c = 250 MHz, f_d = 10 MHz, τ = 0.2 ns, T₀ = 0.3 ns, required MTBF 100 years. Find the needed resolution time. Is one flip-flop with 2.5 ns of slack enough? If each synchronizer stage provides T − 0.5 ns of resolution, how many stages are needed?

**Solution.** T₀·f_c·f_d = 0.3e-9 × 2.5e8 × 1e7 = 7.5e5 s⁻¹; MTBF target = 100 × 3.156e7 = 3.16e9 s. t_r = 0.2 × ln(3.16e9 × 7.5e5) = 0.2 × ln(2.37e15) ≈ 0.2 × 35.4 = 7.08 ns. One flop with 2.5 ns: MTBF = e^12.5/7.5e5 ≈ 2.7e5/7.5e5 ≈ 0.36 s, hopeless. Each stage gives 4 − 0.5 = 3.5 ns: two stages give 7.0 ns (MTBF ≈ 67 years, just short); three give 10.5 ns (MTBF ≈ 8.4e16 s). Use three stages or a flip-flop with smaller τ.

**P10 (PLL and DLL).** (a) A PLL makes 160 MHz from a 20 MHz crystal. Find N. With C = 200 pF, I_cp = 40 µA and K_VCO = 2π × 80 MHz/V, find ω_n and the R for ζ = 1. (b) Why might a designer prefer a DLL to a PLL to cancel the 2 ns delay of a clock buffer at 100 MHz?

**Solution.** (a) N = 160/20 = 8. ω_n = √(40e-6 × 5.027e8 / (2π × 8 × 200e-12)) = √(20 106 / 1.005e-8) = √(2.0e12) ≈ 1.41e6 rad/s (f_n ≈ 225 kHz). R = 2ζ/(C·ω_n) = 2/(200e-12 × 1.414e6) ≈ 7.07 kΩ. (b) Only alignment is needed, not multiplication. The DLL is first order and unconditionally stable, does not accumulate jitter (no oscillator) and locks quickly; its delay line only has to supply 10 − 2 = 8 ns.

## Check yourself

Can a positive capture skew increase allowed max delay and create a new minimum-delay violation at the same time? Yes; evaluate both inequalities. With δ = t_capture − t_launch > 0, the setup bound t_cq,max + t_logic,max ≤ T + δ − t_su is relaxed by δ, while the hold bound t_cq,cd + t_logic,cd ≥ t_hold + δ is tightened by the same δ (see Worked example 1 at δ = +0.4 ns).

## Paired lab

Compute signed-skew setup and hold margins. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/09-timing.py)
- [Rust](../examples/rust/09-timing.rs)
