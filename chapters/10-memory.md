# 10. Designing Memory and Array Structures

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Classify memories (function, access pattern, volatility, ports) and draw the architecture of a memory: core array, row and column decoders, sense amplifiers, I/O, and the hierarchical (banked) version.
- Explain NOR and NAND ROM cells, how data is encoded, and estimate word-line and bit-line delays.
- Explain floating-gate nonvolatile memories (EPROM, EEPROM, flash): threshold shift from stored charge, hot-electron and Fowler-Nordheim programming, erase mechanisms.
- Analyse the 6T SRAM cell: derive the cell-ratio condition for read stability and the pull-up-ratio condition for writability, and size a cell numerically.
- Analyse the 1T DRAM cell: compute the charge-sharing read signal ΔV = (V_bit − V_pre)·C_s/(C_s + C_bl), explain destructive read, restore and refresh, and describe the 3T cell.
- Design peripheral circuits: NOR/NAND row decoders with predecoding (transistor counts), differential and latch-based sense amplifiers, word-line and bit-line drivers.
- Explain soft errors, apply a Hamming code (encode, find and correct an error), estimate the yield gain from redundancy, and identify the main power components of memories.

## Memory classification

Memories are classified along several independent axes:

| Axis | Categories |
|---|---|
| Function | **RWM** (read-write memory: SRAM, DRAM), **ROM** (contents fixed at manufacture: mask ROM), **NVRWM** (nonvolatile read-write: EPROM, EEPROM, flash; writing is much slower than reading and limited in cycles) |
| Access pattern | **random access** (any word in about the same time), **serial** (FIFO, LIFO/stack, shift register: order is implied), **content-addressable** (CAM: search by data, return match/address) |
| Volatility | volatile (data lost without supply: SRAM, DRAM), nonvolatile (ROM, EPROM, EEPROM, flash) |
| Storage mechanism | static (positive feedback holds data while powered: SRAM), dynamic (charge on a capacitor, needs refresh: DRAM) |
| Ports | single port, multi-port (e.g. register files with several read and write ports) |

Figures of merit: capacity (bits), organisation (words × bits per word), **read access time** (address or request to valid data), **write time**, **cycle time** (minimum time between successive accesses; for DRAM larger than access time because of precharge and restore), area per bit, power (active and standby/retention), and for NVRWM program/erase time and endurance.

The name "RAM" is historical: both SRAM and DRAM are RWMs with random access, and ROMs are random access too.

## Array organization

### From the naive organisation to a square array

A memory of N words × M bits could be built as N rows of M cells with an N-way decoder selecting one row. For N = 2²⁰ that gives an absurd aspect ratio (a million rows, a few columns): the bit lines would be enormously long (slow, large capacitance) and the decoder would need 2²⁰ outputs.

The standard solution stores several words per row. With A = log₂N address bits split into K column bits and A − K row bits:

```text
rows        = 2^(A−K)
cells/row   = M · 2^K
row decoder:    A − K bits  -> one of 2^(A−K) word lines
column decoder: K bits      -> selects M of the M·2^K bit lines
```

K is chosen to make the array roughly square, balancing word-line length (row delay) against bit-line length (column delay).

### Worked example 1: organising a 1 Mbit SRAM as 128K × 8

N = 128K = 2¹⁷ words, M = 8 bits, total 2²⁰ cells. A square array is 1024 × 1024. Each row then holds 1024/8 = 128 words, so K = log₂128 = 7 column bits and 17 − 7 = 10 row bits (2¹⁰ = 1024 rows). Check: 10 + 7 = 17 = log₂(128K) ✓. In each access one word line rises, 1024 cells drive their bit lines, and the column decoder routes 8 of the 1024 columns (one out of every 128) to the sense amplifiers and I/O.

### Hierarchical (banked) architecture

For large memories, one square array still has very long word and bit lines. The array is therefore split into blocks (banks), each with local decoders and sense amplifiers. Extra block-address bits select one block; the others stay idle. Benefits: shorter local word and bit lines (faster), and **only the selected block is activated** (much lower power). Cost: block decoders, more sense amplifiers, global routing. Example: the 1024 × 1024 array above as four 512 × 512 blocks needs 2 block-address bits; each block has 512 word lines (9 row bits) and 512 columns holding 64 words (6 column bits): 2 + 9 + 6 = 17 ✓.

### Building blocks of a memory

```text
               column address
                     │
            ┌────────▼─────────┐
 row   ┌───►│   bit-line       │
 addr  │    │   precharge      │
  ──►[Row   ├──────────────────┤
     decoder│    core array    │  word lines horizontal,
     + WL   │  2^(A−K) rows ×  │  bit lines vertical
     drivers│  M·2^K columns   │
       │    ├──────────────────┤
       │    │ column decoder / │
       │    │ mux, sense amps, │
       │    │ write drivers    │
       │    └────────┬─────────┘
       │          I/O buffers ──► data (M bits)
   timing & control (clocks, ATD, precharge, sense enable)
```

Distinguish clearly: **capacity** (bits), **ports** (simultaneous independent accesses), **latency** (access time), **throughput** (accesses per second, set by cycle time and pipelining/banking), and **overhead** (refresh in DRAM, precharge, control).

## Read-only storage

### NOR ROM

Word lines run horizontally (polysilicon gates), bit lines vertically (metal). Each bit line has a pull-up: either a PMOS load that is always on (pseudo-NMOS, Chapter 4) or a clocked precharge PMOS. At each cell position an NMOS transistor is either **present** (gate on the word line, drain on the bit line, source to ground) or **absent**.

- The selected word line goes high (all others low). If a transistor is present at the crossing, it pulls the bit line low; if absent, the pull-up keeps it high.
- Hence in a NOR ROM: **transistor present = 0, absent = 1** (with this active-high word line convention). Each bit line computes the NOR of the word lines that have a transistor on it, hence the name.
- Programming is a mask choice: diffusion, contact or threshold-implant layer decides where working transistors exist. A contact-programmed ROM can be finalised late in the process.

NOR ROM is fast (a single transistor discharges the bit line) but less dense: every transistor needs a ground connection and a bit-line contact (shared between two neighbouring cells).

With a static (pseudo-NMOS) load, the PMOS must be weak enough that V_OL stays low (same ratio analysis as the pseudo-NMOS gate in Chapter 4) and it burns static current whenever a bit line is low. A precharged (dynamic) NOR ROM avoids this: bit lines are precharged high, then the word line rises and present transistors discharge their bit lines.

### NAND ROM

Each bit line is the top of a series chain of NMOS transistors (typically 8 to 16) whose bottom connects to ground; a pull-up sits at the top. Positions with no transistor are replaced by a short (in practice a depletion-implanted or always-on device).

- All **unselected** word lines are held high (their transistors conduct); the **selected** word line goes **low** (active-low decoding).
- If a transistor is present at the selected position, it turns off, the chain is broken and the bit line stays high: **present = 1**. If it is absent (short), the chain conducts and the bit line is pulled low: **absent = 0**.

NAND ROM is denser (no contacts inside the chain, no ground line per cell) but slow: the discharge current flows through the whole series chain, and the Elmore delay of the chain grows quadratically with its length.

### ROM timing

**Word-line delay.** The word line is polysilicon loaded by every cell gate: a distributed RC line with delay ≈ 0.38·R·C (Chapter 8), where R and C are the totals. Because both grow with length, delay grows with the square of the number of cells.

**Bit-line delay.** NOR: one transistor (with resistance R_on) discharges C_bl, τ ≈ R_on·C_bl, or with a constant cell current I_cell the time to develop a swing ΔV is t = C_bl·ΔV/I_cell. NAND: chain of N transistors of resistance R with internal node capacitance C_n and output capacitance C_out at the top:

```text
τ_NAND = R·C_n·N(N−1)/2 + N·R·C_out          (Elmore, node i sees i·R to ground)
```

### Worked example 2: word-line and bit-line delay

(a) A ROM word line crosses 512 cells. Cell pitch 10 µm, poly width 1 µm (10 squares per cell), silicided poly 4 Ω/□, capacitance 3 fF per cell (gate plus wire).

```text
R = 512 × 10 × 4 Ω  = 20.5 kΩ
C = 512 × 3 fF      = 1.54 pF
t ≈ 0.38·R·C        = 0.38 × 20 480 × 1.536e-12 ≈ 12.0 ns
```

Twelve nanoseconds just for the word line is unacceptable. Unsilicided poly at 20 Ω/□ would be 5 times worse (≈ 60 ns). Splitting the line into 4 segments, each driven by its own driver (or strapping it with metal every 128 cells), divides both R and C of each segment by 4 and the delay by 16: 12.0/16 ≈ 0.75 ns.

(b) Bit line: with R = 5 kΩ per transistor, C_n = 5 fF, C_out = 100 fF, an 8-transistor NAND chain gives τ = 5k × 5f × 28 + 8 × 5k × 100f = 0.7 + 4.0 = 4.7 ns. A NOR bit line with C_bl = 300 fF (more cells on one line) and one 5 kΩ transistor gives τ = 1.5 ns. NOR wins on speed, NAND on density.

## Nonvolatile read-write memories

### The floating-gate transistor

All three families (EPROM, EEPROM, flash) store a bit as charge on a **floating gate** (FG): a polysilicon gate completely surrounded by oxide, placed between the control gate (CG, the word line) and the channel. Charge placed on the FG stays there for years because the oxide barrier is high.

Capacitive model: the FG couples to the control gate (C_CG), drain (C_D), source (C_S) and substrate (C_B), total C_T. With stored charge Q_FG:

```text
V_FG = (C_CG·V_CG + C_D·V_D + C_S·V_S + C_B·V_B + Q_FG) / C_T
```

The transistor conducts when V_FG exceeds its intrinsic threshold V_T,FG. With source, drain (for this estimate) and body at 0, the control-gate voltage needed is

```text
V_T,CG = (C_T/C_CG)·V_T,FG − Q_FG/C_CG     =>    ΔV_T = −Q_FG / C_CG
```

Electrons on the FG (Q_FG < 0) **raise** the threshold seen from the word line. Reading applies a word-line voltage between the "erased" (low) and "programmed" (high) thresholds: an erased cell conducts, a programmed one does not.

Numbers: C_CG = 2 fF and Q_FG = −6 fC give ΔV_T = +3 V, which is 6·10⁻¹⁵/1.6·10⁻¹⁹ ≈ 37 500 electrons.

### Programming and erase mechanisms

- **Channel hot-electron injection (CHE):** high drain voltage plus high control-gate voltage. Electrons accelerated by the strong lateral field near the drain gain enough energy to cross the Si–SiO₂ barrier (about 3.1 to 3.2 eV) and are pulled onto the floating gate by its positive potential. Fast (microseconds) but needs significant current, so a limited number of cells can be programmed in parallel.
- **Fowler-Nordheim (FN) tunnelling:** a very high oxide field (order 10 MV/cm) across a thin oxide (around 10 nm) lets electrons tunnel through the triangular barrier. Current density grows extremely steeply with field, J ∝ E²·exp(−B/E). Works in both directions (inject or remove electrons) depending on polarity, with tiny currents, so many cells can be written at once, but each takes milliseconds.
- **UV erase:** ultraviolet photons give the stored electrons enough energy to escape over the barrier.

### EPROM

A single floating-gate transistor per cell (very dense). Programmed by CHE with elevated voltages. Erased only by exposing the whole chip to UV light through a quartz window in the package for many minutes; erase is all-or-nothing and the chip must usually be removed from the board. One-time-programmable (OTP) parts use the same cell in a cheap windowless plastic package. Endurance is limited (the oxide degrades with programming).

### EEPROM (E²PROM)

The FLOTOX cell (floating-gate tunnelling oxide) adds a small region of thin tunnelling oxide over the drain, so the cell can be both programmed and erased electrically by FN tunnelling of either polarity, byte by byte, in the system.

Problem: erasing removes electrons, and removing *too many* leaves the floating gate positive, turning the cell into a depletion device that conducts even when not selected, corrupting the column. The tunnelling charge is hard to control exactly. Therefore each EEPROM cell has an **access (select) transistor** in series: a 2-transistor cell, larger than EPROM or flash, which is the price of byte-level electrical erasure.

### Flash memory

Flash combines EPROM density (one transistor per cell, no select device) with electrical erase:

- **NOR flash** (e.g. the ETOX-type cell): program by CHE, erase by FN tunnelling from the floating gate to the source, a whole block at once ("in a flash").
- **NAND flash:** cells in series chains as in the NAND ROM, programmed and erased by FN tunnelling; densest, sequential page-oriented access, slower random read.

Over-erasure is controlled by algorithms rather than a select transistor: all cells of a block are first programmed (so they start equal), then erased with short pulses, each followed by a **verify** read, until every cell is below the erase threshold but none is depleted. Programming likewise uses program-verify pulses. Erase granularity is a block, not a byte.

| | EPROM | EEPROM | Flash |
|---|---|---|---|
| Cell | 1T | 2T (cell + select) | 1T |
| Program | CHE | FN tunnelling | CHE (NOR) or FN (NAND) |
| Erase | UV, whole chip, off-board | FN, per byte, in system | FN, per block, in system |
| Density | high | low | high |

## SRAM cell and periphery

### The 6T cell

```text
          BL                                  BL̄
           │      VDD               VDD        │
           │       │                 │         │
           │     [M2 p]            [M4 p]      │
           │       │                 │         │
 WL ──[M5 n]───────Q ───┐     ┌───── Q̄ ─────[M6 n]── WL
           │       │    └──┐┌─┘      │         │
           │     [M1 n]   gates     [M3 n]     │
           │       │    cross-coupled│         │
           │      GND               GND        │
```

M1/M2 form one inverter and M3/M4 the other; their outputs Q and Q̄ drive each other's inputs (a bistable latch). M5 and M6 are NMOS access (pass) transistors gated by the word line WL, connecting Q to the bit line BL and Q̄ to BL̄. Reading and writing both use the access transistors, so their strength must be traded against the inverters: read requires the access transistor to be **weaker** than the pull-down, write requires it to be **stronger** than the pull-up.

Historical note: high-density SRAMs of the early 1990s often used a **4T cell with resistive loads** (undoped polysilicon resistors of very high value stacked above the NMOS devices) in place of M2 and M4, saving area. The load only needs to supply leakage; for example with 10 GΩ loads at 3.3 V, 1 Mbit of cells draws about 3.3/10¹⁰ × 2²⁰ ≈ 0.35 mA of standby current. The trade-off is poorer stability and a high-impedance "1" node.

### Read operation and read stability (cell-ratio condition)

Read sequence: precharge BL and BL̄ to V_DD; raise WL; the side storing 0 (say Q = 0) discharges its bit line slowly through M5 and M1; a sense amplifier detects the small difference between BL and BL̄.

Danger: while BL is still at V_DD, current flows from BL through M5 into node Q, raising V_Q by ΔV. If ΔV exceeds the switching threshold of the other inverter (M3/M4), the cell flips: a **destructive read**. Design rule: keep ΔV below about V_Tn so M3 stays (nearly) off.

Derivation (long-channel square law, body effect neglected, both NMOS with the same k'_n). At the moment of interest V_BL = V_DD, V_Q = ΔV:

- M5: V_GS = V_DD − ΔV, V_DS = V_DD − ΔV > V_GS − V_Tn ⇒ **saturated**.
- M1: V_GS = V_DD (Q̄ = 1), V_DS = ΔV small ⇒ **linear**.

Equate the currents:

```text
(k'_n/2)(W/L)_5 (V_DD − ΔV − V_Tn)² = k'_n (W/L)_1 [ (V_DD − V_Tn)ΔV − ΔV²/2 ]

Cell ratio CR = (W/L)_1 / (W/L)_5 :

CR = (V_DD − ΔV − V_Tn)² / ( 2(V_DD − V_Tn)ΔV − ΔV² )             (CR needed for a given ΔV)
```

Writing V' = V_DD − V_Tn, the equation becomes CR·(2V'ΔV − ΔV²) = (V' − ΔV)², i.e. (1 + CR)ΔV² − 2V'(1 + CR)ΔV + V'² = 0, whose physical (smaller) root is

```text
ΔV = (V_DD − V_Tn) · ( 1 − √( CR/(1 + CR) ) )
```

ΔV falls as CR grows: a stronger pull-down relative to the access transistor keeps the "0" node lower. With V_DD = 3.3 V, V_Tn = 0.7 V (V' = 2.6 V):

| CR | 1.0 | 1.5 | 2.0 | 2.52 | 3.0 |
|---|---|---|---|---|---|
| ΔV (V) | 0.76 | 0.59 | 0.48 | 0.40 | 0.35 |

To keep ΔV ≤ V_Tn = 0.7 V needs CR ≥ 1.15; for a safer ΔV ≤ 0.4 V, CR ≥ 2.52. (Short-channel velocity saturation changes the numbers but not the conclusion; practical designs use CR of roughly 1.2 to 2 or more.)

### Write operation and writability (pull-up-ratio condition)

To write 0 into a cell holding Q = 1: drive BL to 0 and BL̄ to V_DD with strong write drivers, then raise WL. Node Q must be pulled low enough to flip the cell, while M2 (the PMOS pull-up of the Q side, on because Q̄ = 0) fights back. (The other side helps: once Q drops, M3 turns off and BL̄ through M6 can raise Q̄; but the cell is designed so the Q side alone can win.) Requirement: pull V_Q down to at most V_Tn so that M3 turns off and the latch regenerates.

At V_Q = V_Tn:

- M5: V_GS = V_DD, V_DS = V_Q small ⇒ **linear**.
- M2: V_SG = V_DD (Q̄ = 0), V_SD = V_DD − V_Q ≥ V_DD − |V_Tp| when V_Q ≤ |V_Tp| ⇒ **saturated**.

```text
(k'_p/2)(W/L)_2 (V_DD − |V_Tp|)² = k'_n (W/L)_5 [ (V_DD − V_Tn)V_Q − V_Q²/2 ]

Pull-up ratio PR = (W/L)_2 / (W/L)_5 :

PR ≤ (μ_n/μ_p) · [ 2(V_DD − V_Tn)V_Q − V_Q² ] / (V_DD − |V_Tp|)²     with V_Q = V_Tn
```

With V_DD = 3.3 V, V_Tn = |V_Tp| = 0.7 V, μ_n/μ_p = 2.5, V_Q = 0.7 V: PR ≤ 2.5 × (3.64 − 0.49)/2.6² = 2.5 × 3.15/6.76 ≈ 1.16. The PMOS pull-up must be no stronger (in W/L) than about 1.16 times the access transistor; in practice it is made minimum size.

Ordering of strengths that results: **pull-down > access > pull-up** (in drive), which is why the NMOS pull-downs are the widest devices in a 6T cell.

### Worked example 3: sizing a 6T cell

Process: L = 0.5 µm for all devices, V_DD = 3.3 V, V_Tn = |V_Tp| = 0.7 V, μ_n/μ_p = 2.5. Access transistors M5, M6: W = 1.0 µm (W/L = 2). Specification: read disturbance ΔV ≤ 0.4 V; write must pull Q below V_Tn.

1. Read stability: CR ≥ (2.6 − 0.4)²/(2 × 2.6 × 0.4 − 0.16) = 4.84/1.92 = 2.52. So (W/L)_1 ≥ 2.52 × 2 = 5.04 ⇒ W_1 ≥ 2.52 µm. Choose W_1 = W_3 = 2.6 µm (CR = 2.6).
2. Check: ΔV = 2.6 × (1 − √(2.6/3.6)) = 0.39 V ≤ 0.4 V ✓.
3. Writability: PR ≤ 1.16 ⇒ (W/L)_2 ≤ 2.33 ⇒ W_2 ≤ 1.16 µm. Choose W_2 = W_4 = 1.0 µm (PR = 1.0).
4. Check: solving 1.0 × (1/2)(2.6)² = 2.5 × (2.6·V_Q − V_Q²/2) for V_Q gives V_Q ≈ 0.59 V < 0.7 V ✓ (the write succeeds with margin; at the limit PR = 1.165 the same equation gives V_Q = 0.70 V).

Final cell: pull-downs 2.6/0.5, access 1.0/0.5, pull-ups 1.0/0.5 (µm/µm).

### Read timing and why sense amplifiers are needed

A cell has small devices; its read current I_cell must discharge a bit line with capacitance C_bl (all junctions of the access transistors on the line plus wire). With I_cell = 100 µA and C_bl = 1 pF, a full 3.3 V swing would take C·ΔV/I = 33 ns; developing only 0.2 V takes 2 ns. Sense amplifiers detect the small swing, and limiting the swing also saves power (charge drawn ∝ ΔV).

## DRAM and refresh

### The 1T1C cell

One access NMOS and one storage capacitor C_s (typically a few tens of femtofarads, realised as a trench or stacked 3-D capacitor so it stays large as cells shrink). The gate is the word line, the drain the bit line; the other capacitor plate is held at a fixed voltage.

- **Write:** raise WL, drive BL to V_DD or 0; C_s charges to the bit-line voltage. An NMOS passes a "1" only up to V_WL − V_T (with body effect), so the word line is **boosted** to at least V_DD + V_T to store a full V_DD.
- **Read:** precharge BL to V_pre (usually V_DD/2), let it float, raise WL. C_s and C_bl share charge.

### Charge-sharing readout: derivation

Charge conservation between the cell (initially V_bit) and the floating bit line (initially V_pre):

```text
before:  Q = C_s·V_bit + C_bl·V_pre
after:   Q = (C_s + C_bl)·V_final
V_final = (C_s·V_bit + C_bl·V_pre)/(C_s + C_bl)
ΔV = V_final − V_pre = (V_bit − V_pre) · C_s / (C_s + C_bl)
```

The ratio C_s/(C_s + C_bl) is the **transfer ratio**; since C_bl is typically ten or more times C_s, the signal is a small fraction of the stored voltage.

### Worked example 4: DRAM read signal

C_s = 30 fF, C_bl = 300 fF, V_DD = 3.3 V, V_pre = V_DD/2 = 1.65 V. Transfer ratio = 30/330 = 0.0909.

```text
stored "1" (boosted WL, V_bit = 3.3 V):  ΔV = (3.3 − 1.65) × 0.0909 = +0.150 V
stored "0" (V_bit = 0):                  ΔV = (0 − 1.65) × 0.0909 = −0.150 V
"1" without boosting (V_bit ≈ 2.6 V):    ΔV = (2.6 − 1.65) × 0.0909 = +0.086 V
```

Half-V_DD precharge makes the "1" and "0" signals symmetric (±150 mV) when the full levels are stored; without word-line boosting the "1" signal shrinks to 86 mV, which shows why boosting matters. Check: V_final for a stored 1 = (30 × 3.3 + 300 × 1.65)/330 = (99 + 495)/330 = 1.80 V = 1.65 + 0.15 ✓.

### Destructive read, restore, and the read cycle

After charge sharing, the cell voltage equals the bit-line voltage (≈ V_pre ± ΔV): the stored information is destroyed. A cross-coupled **latch-type sense amplifier** on BL and its reference BL̄ amplifies ±ΔV to full rail; because the word line is still high, the full level is written back into the cell (**restore**). Read cycle:

1. Precharge and equalize BL and BL̄ to V_DD/2.
2. Raise (boosted) WL; ΔV develops on BL; BL̄ stays at V_DD/2 as the reference.
3. Fire the sense amplifier (NMOS side, then PMOS side): BL and BL̄ go to opposite rails.
4. Column select passes the selected bit to the I/O lines; the cell has been restored.
5. Lower WL, then precharge again.

The restore and precharge make the **cycle time longer than the access time**.

**Bit-line arrangements:** in a **folded** bit-line array, BL and BL̄ run side by side through the same array, so noise couples equally into both and is rejected as common mode; an **open** bit-line array puts BL and BL̄ in different sub-arrays (denser, noisier). Dummy or reference cells may be used so the reference line sees the same switching disturbance as the active one.

### Refresh

Leakage (junction leakage of the storage node, subthreshold leakage of the access transistor) slowly destroys the stored level. Retention time estimate: t = C_s·ΔV_allowed/I_leak. With C_s = 30 fF, an allowed droop of 0.5 V and a worst-case leakage of 0.1 pA: t = 30·10⁻¹⁵ × 0.5/10⁻¹³ = 0.15 s. Every row must therefore be read and restored periodically (**refresh**) well within that time; reading a row refreshes all cells of that row at once.

Refresh overhead example: 4096 rows refreshed every 64 ms ⇒ one row every 64 ms/4096 = 15.6 µs. If a refresh cycle takes 100 ns, the memory is busy refreshing 100 ns/15.6 µs ≈ 0.64 % of the time.

### The 3T cell (briefly)

```text
WWL ──[M1]── gate of M2 (storage node X, capacitance C_X)
       │
  write bit line                read bit line ──[M3 (gate = RWL)]──[M2 (gate = X)]── GND
```

M1 (gate = write word line) writes the write-bit-line value onto the gate capacitance of M2. To read, the read bit line is precharged high and the read word line turns M3 on: if X holds a 1, M2 conducts and discharges the read bit line; if X holds 0, it stays high. Properties: the read is **non-destructive** and the cell provides gain (M2 drives the bit line), so no delicate charge-sharing sense amplifier is required; the read data is **inverted**; the cell needs separate read and write lines and three transistors, so it is larger than the 1T cell. It still needs refresh. The 3T cell was used in the first commercial DRAMs (early 1970s) and still appears in embedded and register-file designs.

## Peripheral circuits: decoders, sense amplifiers, drivers

### Row decoders

A row decoder with A inputs has 2^A outputs; output i is the AND of the A address literals (true or complemented) that spell i. For example, row 5 of a 3-bit decoder is WL₅ = A₂·Ā₁·A₀.

- **NOR decoder:** WL = AND(literals) = NOR(complemented literals). Implemented as a pseudo-NMOS or dynamic (precharged) NOR per row with A parallel pulldowns: fast (parallel transistors) but static power (pseudo-NMOS) or clocking constraints (dynamic: the address must be stable before evaluation, and all but one row discharge every cycle, costing power).
- **NAND decoder:** an A-input static CMOS NAND followed by an inverter (which also serves as the word-line driver). No static power, but an A-input NAND has an A-high series stack, slow for large A, and loads each address line heavily.

**Predecoding.** Split the address bits into small groups and fully decode each group first (e.g. 2 bits → 4 one-hot lines). Each row then ANDs one line from each group, so the final gate has only A/2 inputs (for 2-bit groups). Benefits: fewer transistors, shorter series stacks (faster), and fewer gates hanging on each address/predecoded line (lower load). It also enables power savings: a predecoded group can include a block-select or clock.

### Worked example 5: transistor count with and without predecoding

8 address bits, 256 rows, static CMOS (a k-input NAND = 2k transistors, inverter = 2).

```text
Direct decoding:
  per row: 8-input NAND (16T) + inverter (2T)        = 18T
  rows:    256 × 18                                  = 4608
  address inverters for complements: 8 × 2           = 16
  total                                              = 4624   (8-high NMOS stack per row)

2-bit predecoding (groups A7A6, A5A4, A3A2, A1A0):
  predecoders: 4 groups × 4 outputs × 2-input AND (NAND+INV = 6T) = 96
  per row: 4-input NAND (8T) + inverter (2T)         = 10T
  rows:    256 × 10                                  = 2560
  address inverters                                  = 16
  total                                              = 2672   (4-high stack)

Saving: 1 − 2672/4624 ≈ 42 %.
```

With groups of 3, 3 and 2 bits: predecoders 16 × 3-input AND (8T) + 4 × 2-input AND (6T) = 152, rows 256 × (3-input NAND + INV = 8T) = 2048, plus 16 ⇒ 2216 (52 % saving, 3-high stack). Fan-out also improves: without predecoding each true or complement address line drives 128 row gates; with 2-bit predecoding each predecoded line drives 256/4 = 64.

### Column decoders and multiplexers

The column decoder selects M of the M·2^K bit lines. Two common forms:

- **Tree decoder** (binary tree of pass transistors controlled directly by the column address bits): 2^(K+1) − 2 pass transistors per output bit (14 for K = 3) and no separate decoder, but K transistors in series in the data path (slow for large K).
- **Decoded (one-hot) multiplexer:** a K-to-2^K decoder (often predecoded) drives 2^K pass transistors, only one in series in the data path: faster, more area for the decoder.

### Sense amplifiers

Purpose: detect a small bit-line difference quickly (speed), reduce the required swing (power), and in DRAM restore the cell.

**Differential (current-mirror) amplifier.** An NMOS differential pair with a PMOS current-mirror load (the same circuit as an analog op-amp input stage), inputs on BL and BL̄, enabled by a tail transistor. It amplifies the difference continuously and rejects common-mode noise. Static current flows while enabled, so it is pulsed. Common in SRAMs, where bit lines stay near V_DD and the amplifier sees a small differential.

**Latch-based (cross-coupled) sense amplifier.** Two cross-coupled inverters whose nodes are connected to BL and BL̄ (or isolated from them by pass gates), enabled by a sense-enable clock after the input difference has developed. Positive feedback amplifies the initial difference exponentially, exactly as in metastability resolution (Chapter 9):

```text
v(t) = ΔV_0 · e^(t/τ),   τ = C/g_m      =>   t_sense ≈ τ · ln(V_final / ΔV_0)
```

Amplifying 0.15 V to 1.65 V (half of 3.3 V) takes τ·ln(11) ≈ 2.4τ; with τ = 0.3 ns that is about 0.72 ns. Latch sense amplifiers are fast, have no static current after resolving, and drive the bit lines to full rail, which is required for DRAM restore. Their weaknesses: they must not be enabled before ΔV exceeds their offset (mismatch would resolve the wrong way), and timing of the enable signal is critical. A replica (dummy) column that mimics the slowest real bit line is often used to time sense enable.

**Precharge and equalization.** Before each access, PMOS devices pull BL and BL̄ to the precharge level and an equalizing transistor shorts them together so the amplifier starts from zero differential.

### Drivers and buffers

- **Word-line drivers** must charge a long, heavily loaded word line from a small decoder gate: a tapered buffer (Chapter 8, optimum stage ratio around e to 4) whose last stage fits the cell pitch. In DRAM the driver delivers the boosted word-line voltage.
- **Write drivers** must overpower the cell through the access transistors, pulling one bit line fully to ground.
- **Output buffers** drive the off-chip load (tens of pF), with tapering and slew control to limit L·di/dt noise.
- **Address-transition detection (ATD):** asynchronous SRAMs have no external clock; an ATD circuit generates an internal pulse whenever any address input changes, which then times precharge, word-line activation and sense enable.

## Other regular arrays

- **FIFO:** first-in first-out buffer, built as a circular SRAM array with read and write pointers (empty/full flags) or as a shift register; used for rate matching and clock-domain crossing (Chapter 9).
- **LIFO (stack):** last-in first-out, with a single pointer.
- **Shift register:** a serial memory; data is moved every cycle (dynamic shift registers are very compact), used for delay lines and video buffers.
- **CAM (content-addressable memory):** each cell is an SRAM cell plus comparison logic (an XOR-type pull-down). The search key is driven onto the bit lines; each row's **match line** is precharged high, and any cell that mismatches pulls it low (a wired NOR). Rows whose match line stays high match; a priority encoder picks one if several match. Used for caches' tag lookup, translation look-aside buffers and routing tables; costs about twice the area and much more power than SRAM because every row is compared at once.
- **PLA (programmable logic array):** a regular AND plane followed by an OR plane, each implemented as pseudo-NMOS or dynamic NOR arrays (NOR-NOR equals AND-OR with inverted inputs and outputs). Product terms are shared among outputs rather than duplicated, which makes it a regular, ROM-like way to implement control logic. A ROM is a PLA whose AND plane is a full decoder (all 2^A minterms).

## Margins and manufacturing

### Margins in arrays

Cell mismatch (random V_T variation between neighbouring transistors), half-selected cells (cells on the selected word line but in unselected columns still see their access transistors turned on and suffer read disturbance during writes), supply noise and sense-amplifier offset all reduce the margins computed with nominal devices. Bit-line coupling in DRAM can be a sizeable fraction of a 100 mV signal, which is why folded bit lines and twisted bit-line pairs are used.

### Soft errors

A **soft error** is a random, non-permanent bit flip (the cell is not damaged). Sources:

- **Alpha particles** from trace uranium and thorium in package materials and solder.
- **Cosmic-ray neutrons** (more important at altitude) that produce secondary charged particles in silicon.

A particle crossing the junction region creates electron-hole pairs (about 3.6 eV per pair in silicon); the charge collected by a storage node can flip it if it exceeds the **critical charge** Q_crit. Estimates: a 5 MeV alpha generates 5·10⁶/3.6 ≈ 1.4·10⁶ pairs ≈ 220 fC in total. A DRAM cell with C_s = 30 fF storing a 1.65 V difference from the sensing reference has Q_crit on the order of 30 fF × 1.65 V ≈ 50 fC, so if even a quarter of the generated charge is collected the bit can flip. Mitigation: keep C_s large (trench/stacked capacitors), purer package materials, polyimide die coatings that stop alphas, and error-correcting codes. SRAM nodes have small capacitance but are actively restored; their Q_crit falls as supply and node capacitance shrink.

### Error-correcting codes: the Hamming code

A single-error-correcting (SEC) Hamming code with r check bits protects m data bits if

```text
2^r ≥ m + r + 1        (each nonzero syndrome must name one of the m + r positions; zero = no error)
```

Check bits needed: m = 4 → r = 3 (the (7,4) code); m = 8 → 4; m = 16 → 5; m = 32 → 6; m = 64 → 7. Adding one overall parity bit gives **SEC-DED** (single-error correction, double-error detection): (39,32) and (72,64) are common memory word formats.

Construction: number bit positions 1 to n. Positions that are powers of two (1, 2, 4, ...) hold check bits; the others hold data. Check bit p (p = 1, 2, 4, ...) is the even parity of all positions whose binary index has bit p set. On read, recompute each parity over the received word including the check bit itself; the resulting bits, read as a binary number (the **syndrome**), give the position of a single error (0 = no error).

### Worked example 6: (7,4) Hamming code

Data d₁d₂d₃d₄ = 1011 placed at positions 3, 5, 6, 7; check bits at positions 1, 2, 4.

```text
position:  1   2   3   4   5   6   7
content:   p1  p2  d1  p4  d2  d3  d4
                   1       0   1   1

p1 = parity of positions 3,5,7 = d1⊕d2⊕d4 = 1⊕0⊕1 = 0
p2 = parity of positions 3,6,7 = d1⊕d3⊕d4 = 1⊕1⊕1 = 1
p4 = parity of positions 5,6,7 = d2⊕d3⊕d4 = 0⊕1⊕1 = 0

codeword (positions 1..7) = 0 1 1 0 0 1 1
```

A soft error flips position 6: received 0 1 1 0 0 0 1.

```text
s1 = parity of positions 1,3,5,7 = 0⊕1⊕0⊕1 = 0
s2 = parity of positions 2,3,6,7 = 1⊕1⊕0⊕1 = 1
s4 = parity of positions 4,5,6,7 = 0⊕0⊕0⊕1 = 1
syndrome s4 s2 s1 = 110₂ = 6   -> flip position 6 back -> 0110011, data 1011 ✓
```

SEC-DED: append the overall parity of the 7 bits (here 0⊕1⊕1⊕0⊕0⊕1⊕1 = 0) to get 01100110. With a single error the overall parity check fails and the syndrome locates it; with two errors (say positions 2 and 5) the syndrome is nonzero (2 ⊕ 5 = 7) but the overall parity *passes*, which identifies an uncorrectable double error instead of "correcting" the wrong bit.

Cost: extra check-bit columns (7/64 ≈ 11 % for (71,64), 8/64 = 12.5 % for (72,64)), encoder/decoder XOR trees in the access path, and read-modify-write for partial-word writes. ECC handles random single-bit errors; it cannot fix many errors in one word, so physically adjacent bits are interleaved into different words.

### Redundancy

Manufacturing defects (particles, opens, shorts) hit a few cells, rows or columns of a large array. Instead of discarding the die, spare rows and columns are added. After test, the faulty row's address is programmed into a comparator (by blowing laser or electrical fuses); when that address is accessed, the spare row is enabled and the faulty one disabled.

Yield model: an array of N rows, each defective independently with probability p. Without spares the die works only if no row is defective; with s spares it works if at most s rows are defective (binomial, approximately Poisson with λ = N·p).

### Worked example 7: yield with spare rows

N = 1024 rows, p = 0.001 (λ ≈ 1.02 defective rows per die on average).

```text
s = 0:  Y = (1 − p)^1024                       ≈ 0.359
s = 1:  Y = P(≤1 defective)                    ≈ 0.727
s = 2:  Y = P(≤2 defective)                    ≈ 0.915
        Poisson check: e^(−1.024)(1 + 1.024 + 1.024²/2) ≈ 0.915 ✓
s = 4:  Y                                      ≈ 0.996
```

Two spare rows (0.2 % area) lift the array yield from 36 % to 92 %. Limits: spares can themselves be defective (ignored here), defects in periphery are not repaired, and clustered or correlated failures (a whole bank, a supply short) defeat redundancy, as stated in the original note.

## Power in memories

### Where the power goes

Active power, for an array with m columns and n rows during one access:

- **Bit lines:** in many designs all m columns of the selected row are activated (DRAM always, since every cell on the row must be sensed and restored). Each costs about C_bl·ΔV_bl·V_DD per access. This is usually the largest term.
- **Word line and decoders:** charging the selected word line and switching decoder nodes, roughly (n + m)-proportional periphery capacitance × V_DD² × f.
- **Sense amplifiers and static (DC) currents:** current-mirror amplifiers, pseudo-NMOS decoders, and the bit-line loads of SRAMs that conduct while a word line is on.
- **I/O and control:** output buffers driving off-chip capacitance.

Standby/retention power: leakage of all cells and peripheral circuits (SRAM), plus refresh (DRAM).

### Power-reduction techniques

- **Partition and activate partially:** banked arrays and **divided word lines** (a global word line plus local word lines enabled only in the selected block) cut the number of active columns.
- **Reduce bit-line swing:** small-swing sensing and pulsed word lines (turn WL off once the sense amplifier has enough signal) limit ΔV_bl.
- **Half-V_DD precharge** in DRAM: each bit-line pair swings V_DD/2 in opposite directions, and equalization recycles the charge (see below).
- **Lower internal supply voltage** (on-chip regulators), since power ∝ V².
- **Static power:** pulsed (clocked) sense amplifiers and decoders instead of static loads; for SRAM standby, lower the array supply or bias to reduce leakage; for DRAM, lengthen the refresh interval at low temperature where leakage is smaller.

### Worked example 8: bit-line power in a DRAM

Each row activation fires 2048 bit-line pairs, C_bl = 300 fF, V_DD = 3.3 V, one activation every 100 ns (10 MHz).

```text
Half-V_DD precharge: per pair one line rises from V_DD/2 to V_DD,
  drawing charge C_bl·V_DD/2 from the supply:
  E_pair = C_bl·(V_DD/2)·V_DD = 300f × 1.65 × 3.3 = 1.63 pJ
  E_row  = 2048 × 1.63 pJ = 3.35 nJ  ->  P = 3.35 nJ × 10 MHz = 33.5 mW
  (at equalization the high and low lines short together back to V_DD/2: no supply charge)

Full-V_DD precharge: per pair one line falls to 0 and must be recharged to V_DD:
  E_pair = C_bl·V_DD² = 3.27 pJ  ->  E_row = 6.69 nJ  ->  P = 66.9 mW
```

Half-V_DD precharge halves bit-line power. Refresh power for the same chip: 4096 rows × 3.35 nJ every 64 ms ≈ 0.21 mW, which dominates standby power in a battery-powered system.

## Common mistakes / exam traps

- **NOR vs NAND ROM encoding:** in a NOR ROM a present transistor reads 0 (active-high word line); in a NAND ROM, with an active-low selected word line, a present transistor reads 1. State your convention.
- **NAND ROM word lines** are held high when *unselected*; the selected one goes low.
- **Square-array arithmetic:** row bits + column bits must equal log₂(number of words), and the column decoder selects M bit lines, not one.
- **Floating-gate sign:** added electrons *raise* V_T; ΔV_T = −Q_FG/C_CG uses the control-gate coupling capacitance, not the total.
- **EEPROM needs a select transistor because of over-erasure;** flash avoids it with erase-verify algorithms and block erase.
- **SRAM ratios:** read stability needs the pull-down stronger than the access (CR = (W/L)_pd/(W/L)_access large); writability needs the pull-up weaker than the access (PR = (W/L)_pu/(W/L)_access small). Do not invert the ratios, and remember the μ_n/μ_p factor in the write condition.
- **Device regions in the derivations:** read: access saturated, pull-down linear; write: access linear, PMOS saturated.
- **DRAM ΔV** uses V_bit − V_pre, not V_bit; with half-V_DD precharge the maximum signal is (V_DD/2)·C_s/(C_s + C_bl). Forgetting the threshold drop of an unboosted word line overestimates the "1" signal.
- **DRAM read is destructive** (restore is part of every read) and cycle time exceeds access time; the 3T cell read is non-destructive but inverting.
- **Refresh does not happen per cell:** one row operation refreshes the whole row.
- **Predecoding counts:** include predecoder gates and address inverters; the row gate input count becomes the number of groups.
- **Latch sense amplifiers must not fire early:** the signal must exceed the offset first.
- **Hamming check bits:** r must satisfy 2^r ≥ m + r + 1 (not 2^r ≥ m); SEC-DED needs one more bit. A nonzero syndrome with good overall parity means a double error.
- **Redundancy and ECC address different failures:** spares fix permanent manufacturing defects found at test; ECC corrects random soft (and some hard) errors in the field.

## Summary / cheat sheet

```text
Organisation: A = log2(N words); K column bits (2^K words/row), A−K row bits; aim square.
NOR ROM:  parallel pulldowns, WL active high, transistor present = 0, fast, larger cell.
NAND ROM: series chain, selected WL low (others high), present = 1, dense, slow.
Distributed word line: t ≈ 0.38·R·C (∝ length²); split/strap to divide by segments².
NAND chain Elmore: τ = R·C_n·N(N−1)/2 + N·R·C_out.

Floating gate: V_FG = (ΣC_i·V_i + Q_FG)/C_T;  ΔV_T = −Q_FG/C_CG.
EPROM: CHE program, UV erase (chip). EEPROM: FN both ways, 2T cell (select).
Flash: 1T, CHE (NOR) or FN (NAND) program, FN block erase with verify.

SRAM read:  CR = (W/L)_pd/(W/L)_acc = (V_DD−ΔV−V_Tn)²/(2(V_DD−V_Tn)ΔV − ΔV²)
            ΔV = (V_DD−V_Tn)(1 − √(CR/(1+CR)))   keep ΔV < V_Tn
SRAM write: PR = (W/L)_pu/(W/L)_acc ≤ (μn/μp)[2(V_DD−V_Tn)V_Q − V_Q²]/(V_DD−|V_Tp|)², V_Q = V_Tn
            strength: pull-down > access > pull-up

DRAM:  ΔV = (V_bit − V_pre)·C_s/(C_s + C_bl);  V_pre = V_DD/2 -> ±(V_DD/2)·ratio
       boost WL ≥ V_DD + V_T; read destructive -> restore; t_ret = C_s·ΔV/I_leak
       refresh interval per row = t_ref/rows
3T cell: non-destructive, inverting, gain, larger.

Decoders: direct A-input NAND per row (2A+2 T); predecode groups of 2-3 bits.
Latch sense amp: t ≈ τ·ln(V_final/ΔV0), τ = C/g_m.
Hamming SEC: 2^r ≥ m + r + 1; check bit p covers positions with bit p set;
             syndrome = error position; +1 overall parity for SEC-DED.
Redundancy: Y = P(defective rows ≤ spares), Poisson λ = N·p.
Bit-line energy/pair: half-V_DD precharge C·V_DD²/2; full precharge C·V_DD².
```

## Practice problems

**P1 (organisation).** A 4 Mbit SRAM is organised as 256K × 16 in a single square array. How many rows and columns, how many words per row, and how many row and column address bits? If it is instead split into 4 square-ish banks of equal size, how do the bits divide?

**Solution.** 4 Mbit = 2²² cells ⇒ 2048 × 2048. Words per row = 2048/16 = 128 ⇒ 7 column bits; rows 2048 ⇒ 11 row bits; 11 + 7 = 18 = log₂(256K) ✓. With 4 banks of 1M cells (1024 × 1024): 2 bank bits, 10 row bits, 1024/16 = 64 words per row ⇒ 6 column bits; 2 + 10 + 6 = 18 ✓.

**P2 (ROM programming).** A 4-word × 4-bit ROM stores 1010, 0111, 0001, 1101 (word 0 first). How many transistors does a NOR ROM need, and how many a NAND ROM (same encoding conventions as in the notes)? During a read of word 2 in the NAND ROM, what are the four word-line voltages?

**Solution.** NOR: one transistor per stored 0: 2 + 1 + 3 + 1 = 7 transistors. NAND: one per stored 1: 2 + 3 + 1 + 3 = 9 (positions storing 0 are shorted). Reading word 2 in the NAND ROM: WL₂ low (0 V), WL₀, WL₁, WL₃ high, so every chain conducts except where word 2 has a transistor; only the last bit line (bit = 1) stays high, giving 0001 ✓.

**P3 (floating gate).** A flash cell has C_CG/C_T = 0.6 and C_D/C_T = 0.1. (a) During programming V_CG = 12 V, V_D = 6 V, source and body 0, and the gate is still uncharged: what is V_FG? (b) Programming ends with Q_FG = −4 fC and C_CG = 1.5 fF: what is the threshold shift and how many electrons is that?

**Solution.** (a) V_FG = 0.6 × 12 + 0.1 × 6 = 7.2 + 0.6 = 7.8 V (high enough, together with the drain field, for hot-electron injection). (b) ΔV_T = −Q_FG/C_CG = 4/1.5 = +2.67 V; electrons = 4·10⁻¹⁵/1.6·10⁻¹⁹ ≈ 25 000.

**P4 (SRAM sizing at 5 V).** V_DD = 5 V, V_Tn = |V_Tp| = 0.8 V, μ_n/μ_p = 2. (a) What cell ratio limits the read disturbance to 0.5 V? (b) With CR = 1.5, what is ΔV, and is the cell safe? (c) What is the maximum pull-up ratio for a successful write?

**Solution.** V' = 4.2 V. (a) CR = (4.2 − 0.5)²/(2 × 4.2 × 0.5 − 0.25) = 13.69/3.95 ≈ 3.47. (b) ΔV = 4.2 × (1 − √(1.5/2.5)) = 4.2 × (1 − 0.7746) ≈ 0.95 V > V_Tn = 0.8 V: the cell can flip on a read; unsafe. (c) PR ≤ 2 × (2 × 4.2 × 0.8 − 0.64)/(4.2)² = 2 × 6.08/17.64 ≈ 0.69: the PMOS pull-up must be weaker than the access transistor (with equal L, W_p ≤ 0.69·W_access).

**P5 (DRAM bit-line length).** V_DD = 3.3 V, half-V_DD precharge, full levels stored, C_s = 30 fF. The sense amplifier needs at least 100 mV. Each cell on a bit line adds 1.5 fF (wire included). How many cells may share a bit line? What signal results with 256 cells?

**Solution.** ΔV = 1.65 × C_s/(C_s + C_bl) ≥ 0.1 ⇒ C_s + C_bl ≤ 16.5·C_s ⇒ C_bl ≤ 15.5 × 30 fF = 465 fF ⇒ at most 465/1.5 = 310 cells; use 256 (a power of two). With 256 cells, C_bl = 384 fF and ΔV = 1.65 × 30/414 ≈ 0.120 V.

**P6 (row decoder).** A 10-bit row decoder (1024 rows) is built in static CMOS. Count transistors for direct decoding and for 2-bit predecoding (five groups), including 2 transistors per address-complement inverter. What is the series stack height in each case?

**Solution.** Direct: 1024 × (10-input NAND 20T + INV 2T) + 10 × 2 = 22 528 + 20 = 22 548; stack height 10 (impractically slow). Predecoded: 5 × 4 × 6 = 120 predecoder transistors; rows 1024 × (5-input NAND 10T + INV 2T) = 12 288; plus 20 ⇒ 12 428 (45 % fewer); stack height 5 (2 in the predecoders).

**P7 (Hamming decode).** A (7,4) Hamming-coded word (positions 1 to 7, check bits at 1, 2, 4) is received as 1110110. Find the syndrome, correct the word and extract the data.

**Solution.** Received bits: b1..b7 = 1,1,1,0,1,1,0. s1 = b1⊕b3⊕b5⊕b7 = 1⊕1⊕1⊕0 = 1; s2 = b2⊕b3⊕b6⊕b7 = 1⊕1⊕1⊕0 = 1; s4 = b4⊕b5⊕b6⊕b7 = 0⊕1⊕1⊕0 = 0. Syndrome = 011₂ = 3 ⇒ flip bit 3: corrected word 1100110. Data at positions 3, 5, 6, 7 = 0, 1, 1, 0 ⇒ 0110. Check: encoding 0110 gives p1 = 0⊕1⊕0 = 1, p2 = 0⊕1⊕0 = 1, p4 = 1⊕1⊕0 = 0 ⇒ 1100110 ✓.

**P8 (check bits and redundancy).** (a) How many check bits does a SEC-DED code need for 32-bit and 64-bit words, and what is the area overhead? (b) A 512-row array has a per-row defect probability of 0.002. What is the yield with 0, 1, 2 and 3 spare rows?

**Solution.** (a) SEC: 2^r ≥ m + r + 1 gives r = 6 for 32 (64 ≥ 39) and 7 for 64 (128 ≥ 72); SEC-DED adds one: 7 and 8 bits, i.e. (39,32) with 7/32 ≈ 22 % overhead and (72,64) with 12.5 %. Wider words amortise ECC better. (b) λ = 512 × 0.002 = 1.024; binomial: Y₀ = 0.998⁵¹² ≈ 0.359, Y₁ ≈ 0.727, Y₂ ≈ 0.915, Y₃ ≈ 0.980.

**P9 (sense timing and power).** A latch sense amplifier with τ = 0.25 ns receives ΔV₀ = 100 mV and must reach 1.65 V. How long does sensing take? If the enable came while the true signal was only 10 mV and the amplifier offset is 20 mV, what happens? Separately, estimate the refresh power of a DRAM with 2048 rows, 1024 bit-line pairs per row, C_bl = 250 fF, V_DD = 3.3 V, half-V_DD precharge and a 32 ms refresh period.

**Solution.** t = 0.25 × ln(1.65/0.1) = 0.25 × 2.80 ≈ 0.70 ns. With 10 mV of signal and 20 mV of offset, the effective input has the wrong sign and the latch resolves to the wrong value; worse, in DRAM it then restores the wrong value into the cell. Refresh: E_pair = 250f × 1.65 × 3.3 = 1.36 pJ; E_row = 1024 × 1.36 pJ = 1.39 nJ; per period 2048 × 1.39 nJ = 2.85 µJ every 32 ms ⇒ P ≈ 89 µW (bit lines only).

## Check yourself

Why is a tiny bitline difference important during a DRAM read? It is the evidence a sense amplifier amplifies and then uses to restore the storage node. After charge sharing the cell itself holds only V_pre ± ΔV, with ΔV = (V_bit − V_pre)·C_s/(C_s + C_bl) (about ±150 mV in Worked example 4), so the stored information exists nowhere else; the latch amplifies it to full rail and writes it back while the word line is still open.

## Paired lab

Measure bitline charge sharing and enforce a read threshold. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/10-memory.py)
- [Rust](../examples/rust/10-memory.rs)
