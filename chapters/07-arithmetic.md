# 7. Designing Arithmetic Building Blocks

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Write the full-adder equations in terms of generate, propagate and delete, use the inverting property, and draw and size the static (mirror), transmission-gate and dynamic full-adder cells.
- Derive the delay of ripple-carry, Manchester (Elmore), carry-bypass, carry-select, square-root carry-select and lookahead/logarithmic adders, choose block sizes optimally, and compare them numerically for 16, 32 and 64 bits.
- Explain how partial products are generated and reduced in array, carry-save and Wallace-tree multipliers, state their critical-path expressions, and recode a multiplier with radix-4 (modified) Booth recoding.
- Compare barrel and logarithmic shifters in transistor count, wiring and delay.
- Reason about power–speed trade-offs in datapaths: voltage scaling through parallelism or pipelining, glitching, operand isolation.

## Arithmetic datapath

A processor datapath is the part that actually moves and transforms data words: adders, ALUs, shifters, multipliers, comparators and register files, connected by buses and steered by multiplexers under the control of a separate controller. Its defining property is **regularity**: the same operation is applied to every bit of an N-bit word.

### Bit-sliced organization

Datapaths are usually laid out **bit-sliced**: one horizontal strip ("slice") per bit holds that bit's register cell, adder cell, shifter cell and mux, and the slice is stacked N times. Data flows horizontally along the slice (operator to operator); control signals (mux selects, shift amounts, carry enables) run vertically and are shared by all slices; the carry is one of the few signals that crosses between slices. Consequences:

- Every cell in a column must be **pitch-matched** (same height as the slice) so wires abut without jogs.
- Wiring, not transistors, often dominates area. A fast adder that needs many long inter-slice wires (lookahead trees) may be a poor choice in a tight bit-sliced layout.
- Width, number representation (unsigned or two's complement), overflow behaviour and latency (pipeline stages) must be fixed before choosing circuits.

### Two's complement reminders

For an N-bit two's-complement word, value = −a_{N−1}·2^{N−1} + ∑_{i=0}^{N−2} aᵢ·2ⁱ. Subtraction A − B is A + B̄ + 1: invert B and set the adder carry-in to 1, so one adder serves both operations. Signed overflow occurs when the carry into the MSB differs from the carry out of it: V = C_N ⊕ C_{N−1}. Example (4 bits): 0111 + 0001 = 1000. The carry into the MSB is 1, the carry out is 0, so V = 1: +7 + 1 = −8 is an overflow. Unsigned overflow is simply C_N = 1.

## Addition and carry

### Full-adder definitions

A full adder adds bits A, B and carry-in Cᵢ, producing sum S and carry-out C_o:

```text
S   = A ⊕ B ⊕ Ci
Co  = A·B + B·Ci + A·Ci            (majority function)
```

It is convenient to classify each bit position by what it does to an incoming carry:

```text
Generate   G = A·B        carry out is 1 regardless of Ci
Propagate  P = A ⊕ B      carry out equals Ci
Delete     D = A'·B'      carry out is 0 regardless of Ci   (also called kill)
```

Exactly one of G, P, D is 1 for each input pair. Then

```text
Co = G + P·Ci        S = P ⊕ Ci
```

(Some texts use P = A + B, the "transmit" form; it gives the same Co because when A = B = 1, G already covers the term, but S = P ⊕ Ci only holds with P = A ⊕ B.)

**Inverting property.** Inverting all inputs of a full adder inverts all outputs:

```text
S(A', B', Ci') = S(A, B, Ci)'      Co(A', B', Ci') = Co(A, B, Ci)'
```

This holds because both functions are self-dual (the majority and three-input XOR functions). It lets a ripple adder drop the inverters in the carry path: odd cells take inverted inputs and produce inverted outputs (verified by enumerating all 8 input combinations in a scratch script).

### Static CMOS full adder and the mirror adder

A direct complementary implementation first builds C̄_o with one complex gate and then reuses it for the sum, using the identity (checked over all inputs)

```text
S = A·B·Ci + Co'·(A + B + Ci)
```

Both complex gates are inverting, so they produce C̄_o and S̄, and output inverters restore polarity. The count is 10 transistors for the carry gate (5 n, 5 p), 14 for the sum gate (7 n, 7 p) and 4 for two inverters: **28 transistors**.

The **mirror adder** is the classic refinement of this circuit. Because the carry function is self-dual, its pull-up network can use the *same* topology as the pull-down network (A and B in series, in parallel with Ci in series with A‖B) instead of the series–parallel dual; the same trick applies to the sum gate. The design rules usually quoted for it:

- The pMOS and nMOS networks are mirror images, which gives a very regular layout and identical rise and fall topologies.
- The carry gate has at most **two** transistors in series in either network; the sum gate has at most three.
- The transistors driven by Ci are placed **closest to the output node** so that the late-arriving carry sees the least internal capacitance still to discharge.
- Only the carry path is critical in a ripple adder, so only the carry-gate transistors are upsized; the sum-gate transistors can be minimum size. The output inverter on C_o can be eliminated with the inverting property (alternate inverted and true cells), leaving one inverting gate per bit in the carry chain.
- The load on C̄_o (sum gate input plus the next cell's carry gate) should be kept small since it lies on the critical path.

### Transmission-gate adder

Build P = A ⊕ B (and P̄) with a transmission-gate XOR, then use transmission-gate multiplexers:

```text
S  = P ? Ci' : Ci          (i.e. S = P ⊕ Ci)
Co = P ? Ci  : A           (if P = 0 then A = B, so Co = A, or equally B)
```

Counting the variant described here: 6 transistors for the XOR, 2 for the inverter making P̄, 2 for an inverter making C̄ᵢ, 4 for each of the two muxes, giving 18 transistors before output buffering; practical cells add restoring buffers, so transmission-gate adders land in the low-to-mid twenties. The important property is that **sum and carry have about the same delay** (each is one mux after P), which matters in multipliers where both sum and carry lie on the critical path. The disadvantage is that pass networks do not restore levels, so long chains need buffers.

### Dynamic adders

In domino logic the full adder's carry gate becomes a precharged nMOS pull-down network followed by a static inverter. Since domino gates are non-inverting, the carry chain can be a cascade of domino carry gates; alternatively np-CMOS alternates n-type and p-type dynamic stages, which pairs naturally with the inverting property (inverted and true carries alternate). Dynamic adders are fast and compact (n-network only), but inherit the dynamic-logic issues of chapter 4: charge sharing on internal nodes, leakage, and the need for monotonic inputs.

### Ripple-carry adder

Chaining N full adders, carry-out to carry-in, gives the ripple-carry adder. The worst case is a carry generated in bit 0 and propagated through every remaining position (for example A = 0111…1, B = 000…01). The delay is

```text
t_adder ≈ (N − 1)·t_carry + t_sum
```

(add a t_setup for computing P and G if those are formed in a separate first stage). Delay is **linear in N**, so the carry gate (not the sum gate) is the circuit to optimize. Ripple adders are the smallest and lowest-energy adders and are the right choice for short words or where delay is not critical.

### Manchester carry chain

The Manchester chain implements the carry path with switches: in bit i, a pass transistor controlled by Pᵢ connects carry node i−1 to node i; Gᵢ forces the node to "carry" and Dᵢ forces it to "no carry". In the common dynamic version the carry nodes (holding C̄) are precharged high while φ = 0; during evaluation (φ = 1) a generate transistor discharges node i when Gᵢ = 1, and the propagate transistors pass the low level along. Delete needs no device: an undisturbed node stays high (no carry). The chain is compact and fast for a few bits, but it is a series chain of switches, so its delay is **quadratic** in length.

**Elmore model.** Model each pass transistor as resistance R and each carry node as capacitance C. For a carry that enters at node 0 and must reach node N, node k sees k·R of resistance shared with the path to the output:

```text
τ_N = ∑_{k=1}^{N} C·(k·R) = R·C·N(N + 1)/2
t_p ≈ 0.69·R·C·N(N + 1)/2
```

Because of the N² growth, chains are limited to about 4 bits and then **buffered**, each buffer restoring the signal and starting a new chain.

**Worked example 1: Manchester chain delay.** R = 5 kΩ per pass transistor, C = 20 fF per node.

```text
N = 4:  t_p = 0.69 · 5 kΩ · 20 fF · (4·5/2) = 0.69 · 100 ps · 10 = 0.69 ns
N = 8:  t_p = 0.69 · 100 ps · 36           = 2.48 ns
8 bits as two 4-bit chains with a 150 ps buffer: 2 · 0.69 + 0.15 = 1.53 ns
N = 16 unbuffered: 0.69 · 100 ps · 136     = 9.38 ns
```

Check: doubling N from 4 to 8 multiplies τ by 36/10 = 3.6 (≈ 4 for large N), as expected for quadratic growth. Splitting the 8-bit chain saves about 38 %.

### Carry-bypass (carry-skip) adder

Group the bits into blocks of M. If every position in a block propagates, the block's carry-out equals its carry-in, so the carry can skip the block through a multiplexer:

```text
BP = P0·P1·…·P_{M−1}       (block propagate)
Co,block = BP ? Ci,block : (carry rippled through the block)
```

The worst case is a carry generated in the first bit, rippling through the first block, skipping all middle blocks, and rippling through the last block (where it cannot skip, because it must produce sums):

```text
t_p = t_setup + M·t_carry + (N/M − 1)·t_bypass + (M − 1)·t_carry + t_sum
```

The (N/M − 1) term counts the bypass muxes of all blocks except the last (the first block's own mux is included). Note that the bypass path does not change the delay when the carry is *generated* inside a block, because a block that generates cannot be skipping at the same time: this false-path argument is what makes the scheme correct and fast.

**Optimal block size.** Treat M as continuous and minimize the M-dependent part 2M·t_carry + (N/M)·t_bypass:

```text
d/dM [2M·t_carry + N·t_bypass/M] = 2·t_carry − N·t_bypass/M² = 0
⇒ M_opt = √(N·t_bypass / (2·t_carry))
```

The delay then grows as √N rather than N. Because the bypass mux adds overhead, a bypass adder only beats ripple above a few bits (in the unit model below, ripple and bypass break even around N = 4 to 8).

### Linear carry-select adder

Each block of M bits computes its sum and carry-out twice in parallel, once assuming carry-in 0 and once assuming 1; when the real carry arrives, a mux selects the right result. Every block, including the first, has a select mux, so

```text
t_add = t_setup + M·t_carry + (N/M)·t_mux + t_sum
M_opt = √(N·t_mux / t_carry)          (minimize M·t_carry + N·t_mux/M)
```

The cost is roughly double the adder hardware plus muxes, and roughly double the switching energy, because both versions toggle.

### Square-root carry-select adder: optimal block sizing

In the linear version, all blocks finish their local additions at the same time (t_setup + M·t_carry), but the selecting carry reaches block k only at t_setup + M·t_carry + k·t_mux. Later blocks therefore wait idly, and they could have been longer. Choose each block as long as possible such that its local results are ready no later than its carry-in:

```text
block k (k = 0, 1, …) of size s_k:
  local results ready:  t_setup + s_k·t_carry
  carry-in arrives:     t_setup + M·t_carry + k·t_mux
  require s_k·t_carry ≤ M·t_carry + k·t_mux   ⇒   s_k = M + k·(t_mux/t_carry)
```

With t_mux = t_carry each block is one bit longer than the previous: M, M+1, M+2, …. For P blocks:

```text
N = ∑_{k=0}^{P−1} (M + k) = P·M + P(P − 1)/2  ≈  P²/2   for P ≫ M
⇒ P ≈ √(2N)
t_add = t_setup + M·t_carry + √(2N)·t_mux + t_sum
```

In general, with r = t_mux/t_carry, N ≈ r·P²/2 so P ≈ √(2N/r) and the mux term is √(2N·t_mux·t_carry). The last block may be truncated if the sizes overshoot N.

**Worked example 2: block sizes.** N = 32, t_mux = t_carry = t_setup = t_sum = 1 unit. Try M = 2: sizes 2, 3, 4, 5, 6, 7 sum to 27 < 32, so a seventh block is needed; it may be up to 8 bits but only 5 remain, giving 2, 3, 4, 5, 6, 7, 5 (P = 7). Delay = 1 + 2 + 7 + 1 = 11 units. Starting from M = 1 (sizes 1…8, last truncated to 4, P = 8) gives 1 + 1 + 8 + 1 = 11 as well, so 11 is the best this unit model allows; the linear select with M = 4 needs 1 + 4 + 8 + 1 = 14. √(2N) = 8 predicts the block count well.

### Carry-lookahead adder

Expanding the recursion C_k = G_k + P_k·C_{k−1} removes the ripple entirely:

```text
C0 = G0 + P0·Cin
C1 = G1 + P1·G0 + P1·P0·Cin
C2 = G2 + P2·G1 + P2·P1·G0 + P2·P1·P0·Cin
C3 = G3 + P3·G2 + P3·P2·G1 + P3·P2·P1·G0 + P3·P2·P1·P0·Cin
```

Every carry is now a two-level function, but the fan-in and the largest series stack grow linearly with N, so a flat lookahead is practical only up to about 4 bits. (A dynamic or Manchester-style implementation shares the common sub-terms, but it reintroduces a series chain.)

The scalable version is **block (hierarchical) lookahead**. Define group generate and propagate for a 4-bit group:

```text
G_{3:0} = G3 + P3·G2 + P3·P2·G1 + P3·P2·P1·G0
P_{3:0} = P3·P2·P1·P0
C3 = G_{3:0} + P_{3:0}·Cin
```

The groups' (G, P) pairs feed a second lookahead level of the same form, which feeds a third, and so on. With radix r (r bits per lookahead unit) the number of levels is log_r N, so the delay is **logarithmic in N**.

### Logarithmic (parallel-prefix) adders

Introduce the **dot operator** on (G, P) pairs, with the higher-order pair on the left:

```text
(G, P) ∘ (G', P') = (G + P·G', P·P')
```

It is **associative** (not commutative), so the group signal G_{i:0}, which equals the carry out of bit i (for Cin = 0, or treat Cin as a bit −1), can be computed by any tree of dot cells. Computing all N prefixes is a parallel-prefix problem with standard solutions:

| Prefix network | Levels | Dot cells | Remark |
|---|---|---|---|
| Kogge–Stone | log₂N | N·log₂N − N + 1 | fan-out 2, many long wires |
| Brent–Kung | 2·log₂N − 1 | 2N − 2 − log₂N | fewest cells, regular, slower |
| Sklansky (divide and conquer) | log₂N | (N/2)·log₂N | fan-out grows to N/2 |

For N = 16 these give 49, 26 and 32 cells; for N = 64, 321, 120 and 192 (all three networks were built in a scratch script and checked against integer addition on random operands). A dot cell is one AND-OR plus one AND; real delay also depends on fan-out and wire length, which the level count ignores. These adders are companion material in the sense that the specific named networks may or may not be named in the 1996 text; the lookahead principle is the core content.

### Delay comparison for 16, 32 and 64 bits

**Worked example 3.** Use a deliberately simple unit-delay model: t_setup = t_carry = t_sum = t_mux = t_bypass = t_dot = 1. Ripple includes a setup stage for a fair comparison. Each architecture uses its best integer block size.

```text
ripple:          1 + (N − 1) + 1
bypass:          1 + M + (N/M − 1) + (M − 1) + 1
linear select:   1 + M + N/M + 1
sqrt select:     1 + M + P + 1,  P blocks of sizes M, M+1, …
prefix (KS):     1 + log2 N + 1
```

| N | Ripple | Bypass (M) | Linear select (M) | √ select (P) | Prefix |
|---|---|---|---|---|---|
| 16 | 17 | 12 (M = 2 or 4) | 10 (M = 4) | 9 (M = 3, P = 4) | 6 |
| 32 | 33 | 16 (M = 4) | 14 (M = 4 or 8) | 11 (P = 7 or 8) | 7 |
| 64 | 65 | 24 (M = 4 or 8) | 18 (M = 8) | 14 (M = 2, P = 10) | 8 |

Checks: bypass N = 32, M = 4: 1 + 4 + 7 + 3 + 1 = 16; M_opt = √(32/2) = 4 agrees. Linear select N = 64, M = 8: 1 + 8 + 8 + 1 = 18; M_opt = √64 = 8 agrees. Square-root N = 64, M = 2: blocks 2…11 sum to 65 ≥ 64, so P = 10 and the delay is 14 (all values recomputed by a search over M in a scratch script).

Lessons: ripple grows as N, bypass and select as √N, lookahead as log N. For 16 bits the differences are modest and the fast adders cost area, wiring and energy; at 64 bits a logarithmic adder is the only way to get a short delay. The unit model flatters the prefix adder, whose cells carry more fan-out and longer wires than a ripple cell.

## Multiplication

### Partial products

For unsigned X (M bits) and Y (N bits),

```text
Z = X·Y = ∑_{i=0}^{M−1} ∑_{j=0}^{N−1} x_i·y_j·2^{i+j}
```

Each bit product x_i·y_j is one AND gate, giving M·N partial-product bits arranged as N rows (one per multiplier bit), each shifted one place left of the previous. The product has M + N bits. Multiplication therefore has three phases: **generate** the partial products, **accumulate** (reduce) them to two rows, and do a **final carry-propagate addition**. Most of the design effort goes into the reduction. For signed (two's-complement) operands each row must be sign-extended to the full product width, or corrected by recoding (Booth, below); and if only an N-bit result is kept, the truncated product differs from the full product, so the dropped low-order bits (rounding) and lost high-order bits (overflow) must be specified.

### Array multiplier

The direct layout places one adder at each partial-product position: N − 1 rows of M adders each, every row adding the next shifted partial product to the running sum from the row above, with carries rippling along the row. It is regular and easy to lay out (a rectangle of identical cells, typically skewed into a parallelogram). Its critical path is subtle because **many paths have the same length**: a signal can start at the least-significant corner, move horizontally along carry chains and vertically through sum outputs, and every such path to the most-significant product bit crosses about the same number of cells. The usual estimate is

```text
t_mult ≈ [(M − 1) + (N − 2)]·t_carry + (N − 1)·t_sum + t_and
```

Two lessons follow. The delay is linear in M + N; and **both t_carry and t_sum appear**, so speeding up only the carry (as in a ripple adder) helps little. An adder with balanced sum and carry delays (such as the transmission-gate adder) suits the array.

### Carry-save multiplier

Instead of rippling carries along each row, pass each adder's carry **diagonally down** to the next row (to the adder one column to the left, which has the right weight). A row of full adders then takes three vectors (two partial results plus a new partial product) and outputs two (sums and carries): a 3:2 compressor, the **carry-save** form. No carry propagates horizontally until the very end, where a **vector-merging adder** combines the final sum and carry rows:

```text
t_mult ≈ t_and + (N − 1)·t_carry + t_merge        (t_sum ≈ t_carry assumed)
```

With a ripple merger t_merge ≈ (M − 1)·t_carry; a fast (lookahead, select) merger shortens it. The array stays regular, and the critical path becomes unique and shorter. This is the structure exercised by the paired lab: the identity a + b + c = (a ⊕ b ⊕ c) + 2·maj(a, b, c) applied bit-wise across words.

### Wallace tree

A carry-save array still reduces the partial products one row at a time: N rows need about N − 2 adder levels. A **Wallace tree** instead applies 3:2 compressors to all rows in parallel: each level turns every group of three rows into two, so the row count shrinks by a factor of about 3/2 per level. The number of full-adder levels needed to get from N rows to 2 follows the sequence of maximum row counts 2, 3, 4, 6, 9, 13, 19, 28, 42, 63, … (each term ⌊1.5 × previous⌋):

| Rows N | 3 | 4 | 6 | 8 | 9 | 16 | 32 | 64 |
|---|---|---|---|---|---|---|---|---|
| Levels | 1 | 2 | 3 | 4 | 4 | 6 | 8 | 10 |

so the reduction delay is O(log_{3/2} N), followed by a fast final adder. The price is an **irregular** structure: wiring between levels is hard to lay out, which is why array multipliers stayed popular in regular datapaths. Rough unit-delay comparison for 16 × 16 (t_and = t_carry = t_sum = 1):

```text
array:                       15 + 14 + 15 + 1          = 45
carry-save + ripple merge:   1 + 15 + 15               = 31
carry-save + log merge:      1 + 15 + (1 + 4 + 1)      = 22   (16-bit merge: 4 prefix levels)
Wallace + log merge:         1 + 6 + (1 + 5 + 1)       = 14   (~30-bit final adder: 5 levels)
```

### Booth recoding

Booth recoding reduces the number of partial products. **Radix-2 Booth** replaces each multiplier bit with a digit dᵢ = y_{i−1} − yᵢ ∈ {−1, 0, +1} (y_{−1} = 0); runs of ones become one +1 and one −1, but the worst-case number of nonzero digits is not reduced, so radix-2 is rarely used in hardware.

**Radix-4 (modified) Booth** scans overlapping triplets (y_{2i+1}, y_{2i}, y_{2i−1}) with y_{−1} = 0, and forms one digit per pair of bits:

```text
d_i = −2·y_{2i+1} + y_{2i} + y_{2i−1}  ∈ {−2, −1, 0, +1, +2}
Y   = ∑ d_i·4^i            (valid for two's-complement Y)
```

| y_{2i+1} y_{2i} y_{2i−1} | 000 | 001 | 010 | 011 | 100 | 101 | 110 | 111 |
|---|---|---|---|---|---|---|---|---|
| dᵢ | 0 | +1 | +1 | +2 | −2 | −1 | −1 | 0 |

Each digit selects 0, ±X or ±2X: a shift and an optional inversion (with a +1 added at the row's LSB for negation), so only N/2 partial products are needed and the reduction tree is roughly halved.

**Worked example 4: radix-4 Booth.** X = 23, Y = −54, both 8-bit two's complement. Y = 11001010. Append y_{−1} = 0 and take triplets from the right:

```text
bits (y1 y0 y−1) = 1 0 0   → d0 = −2
bits (y3 y2 y1)  = 1 0 1   → d1 = −1
bits (y5 y4 y3)  = 0 0 1   → d2 = +1
bits (y7 y6 y5)  = 1 1 0   → d3 = −1
check: −2 + (−1)·4 + (+1)·16 + (−1)·64 = −2 − 4 + 16 − 64 = −54  ✓
```

Partial products (16-bit two's complement, sign-extended):

```text
d0·X·4^0 = −46    1111111111010010
d1·X·4^1 = −92    1111111110100100
d2·X·4^2 = +368   0000000101110000
d3·X·4^3 = −1472  1111101001000000
sum      = −1242  1111101100100110
```

and 23 × (−54) = −1242 ✓. Four partial products instead of eight. (The recoding was also checked exhaustively for all 8-bit signed X and Y in a scratch script.) In hardware the sign extension of each row is not done with long strings of ones; standard tricks precompute the constant they contribute.

## Shifting and other operators

### Barrel shifter

A barrel shifter with N data bits and shifts 0 … M−1 uses an array of N × M pass transistors (or transmission gates): output bit i is connected to input bit i + k by the transistor in row k, and the shift amount is supplied **one-hot decoded** (exactly one of sh0 … sh_{M−1} high). Properties:

- Every signal passes through **exactly one** transistor, so the delay is nearly independent of the shift amount (but the output nodes carry M transistor drains, so their capacitance grows with M).
- The area is dominated by **wiring**: each bit slice must be crossed by M diagonal data wires and M vertical control lines, so the cell width grows with M. The layout is very regular.
- It needs a decoder for the shift amount.

### Logarithmic shifter

A logarithmic shifter has ⌈log₂ M⌉ stages; stage j shifts by 2^j or passes through, controlled directly by bit j of the binary shift amount (no decoder). Each stage is N 2:1 muxes, 2 pass transistors each:

```text
transistors (pass devices only):  barrel  N·M        logarithmic  2·N·log2(M)
```

| N | Max shift M | Barrel | Logarithmic | Log stages |
|---|---|---|---|---|
| 4 | 4 | 16 | 16 | 2 |
| 8 | 8 | 64 | 48 | 3 |
| 16 | 16 | 256 | 128 | 4 |
| 32 | 32 | 1024 | 320 | 5 |
| 32 | 8 | 256 | 192 | 3 |

The logarithmic shifter's signal crosses log₂M pass devices in series, so its delay grows (roughly quadratically in the number of unbuffered stages, by the same Elmore argument as the Manchester chain) and buffers are inserted between stages. Its wiring is also less heavy: the longest wire in stage j spans 2^j bit slices. Both structures also implement **rotation** (bits leaving one end re-enter at the other) by wrapping the wires around, and arithmetic right shifts by feeding copies of the sign bit into the vacated positions. Rule of thumb: barrel shifters suit small maximum shifts, logarithmic shifters suit large ones (word-width shifts in a 32- or 64-bit datapath).

### Other operators

Comparators reuse the adder: A − B followed by tests on the carry-out (unsigned) or sign and overflow (signed); equality is an XNOR per bit followed by a wide AND (a tree). Iterative division and square root reuse an adder and shifter over many cycles, trading cycles for area. Choose dedicated fast units only when operand statistics, width and latency targets justify them.

## Energy, delay, and physical organization

### Where datapath energy goes

Dynamic energy per operation is ∑ α·C·V_DD² over the nodes, so arithmetic power depends on architecture, not just circuits:

- **Glitching.** In a ripple adder a sum bit may toggle several times as the carry ripples through; in an array multiplier, unequal path lengths through the array create many spurious transitions. Balanced structures (Wallace trees, carry-save with balanced paths) glitch less.
- **Duplicated hardware.** Carry-select computes two results and throws one away; lookahead trees add many cells and long wires. Faster adders spend more energy per addition.
- **Transistor sizing.** Upsize only cells on the critical path (the carry gate of a mirror adder, not its sum gate).

A useful single figure of merit is the energy-delay product, E·t: an architecture that halves delay but doubles energy is no better by this measure.

### Trading speed for power: voltage scaling

If an architecture is faster than needed, the extra speed can be converted into lower supply voltage, and P ∝ V_DD² falls faster than the delay rises.

**Worked example 5: parallel and pipelined datapaths.** Assume a gate delay t ∝ V_DD/(V_DD − V_T)² (square-law), V_T = 0.8 V, reference datapath at 5 V and clock f.

- **Parallel.** Duplicate the datapath and alternate operands between the two copies, each running at f/2, with an output mux. Each copy may now be twice as slow. Solving V/(V − 0.8)² = 2·5/(4.2)² gives V ≈ 3.16 V. If duplication plus muxing and routing increases total switched capacitance by 2.15×, then

  ```text
  P_par / P_ref = 2.15 · (3.16/5)² · (1/2) ≈ 0.43
  ```

- **Pipelined.** Insert a register halfway through the logic, so each stage has half the logic depth at the same clock f; again each stage may be twice as slow, so V ≈ 3.16 V. With 15 % extra capacitance for the registers,

  ```text
  P_pipe / P_ref = 1.15 · (3.16/5)² ≈ 0.46
  ```

Both keep the same throughput at less than half the power; parallelism costs area, pipelining costs latency. (The 2.15 and 1.15 overheads are illustrative assumptions; the voltage was found numerically.)

### Other techniques

- **Operand isolation:** latch or gate the inputs of a unit whose result is not needed this cycle, so its internal nodes do not switch. Clock gating removes clock activity in idle registers. They are complementary.
- **Data representation:** sign-magnitude buses toggle fewer bits than two's complement for small signals of changing sign; carry-save outputs can be kept redundant through several operations to avoid repeated carry propagation.
- **Physical organization:** a bit-sliced layout with pitch-matched cells keeps wires short; place pipeline registers where the datapath is narrow; account for the wire load of long control lines and of lookahead trees, which the unit-delay comparison above ignored.

## Common mistakes / exam traps

- Using P = A + B in S = P ⊕ Ci. That sum formula needs P = A ⊕ B; P = A + B only works in the carry equation.
- Forgetting the sum delay or the setup stage in an adder delay expression, or counting N carries instead of N − 1 in a ripple adder.
- Treating the Manchester chain delay as linear. It is RC·N(N + 1)/2 (Elmore), which is why chains are buffered every few bits.
- In carry-bypass, letting the last block skip. The last block must ripple (M − 1 cells) to produce its sums; and there are N/M − 1 bypass muxes, not N/M.
- Claiming carry-bypass handles "carry generated inside a block, then the block skips". A generating block cannot have all its P = 1, so that path is false.
- In square-root carry-select, making blocks grow when t_mux ≠ t_carry by one bit each. The increment is t_mux/t_carry bits per block.
- Writing the dot operator as commutative. (G, P) ∘ (G', P') ≠ (G', P') ∘ (G, P); the higher-order group goes on the left.
- Optimizing only t_carry in an array multiplier. Its critical path contains about N − 1 sum delays as well.
- Mis-forming radix-4 Booth triplets: they overlap by one bit, and y_{−1} = 0 is appended on the right. Digit 111 is 0 and 100 is −2.
- Saying a barrel shifter uses log₂M stages. That is the logarithmic shifter; the barrel uses one transistor level and N·M devices with a decoded shift amount.
- Assuming the fastest adder is always best. For short words, or when energy or layout area dominates, ripple or Manchester chains win.

## Summary / cheat sheet

```text
Full adder     S = A⊕B⊕Ci,  Co = AB + BCi + ACi = G + P·Ci,  S = P⊕Ci
               G = AB, P = A⊕B, D = A'B';  inverting property: all inputs inverted ⇒ outputs inverted
Mirror adder   28 T (24 + 2 inverters); carry stack ≤ 2; Ci transistors next to output; size carry gate only
TG adder       S = P ? Ci' : Ci,  Co = P ? Ci : A;  t_sum ≈ t_carry
Ripple         t = (N−1)·t_carry + t_sum
Manchester     t_p = 0.69·R·C·N(N+1)/2   → buffer every ~4 bits
Bypass         t = t_setup + M·t_c + (N/M − 1)·t_bypass + (M−1)·t_c + t_sum,   M_opt = √(N·t_bypass/(2t_c))
Linear select  t = t_setup + M·t_c + (N/M)·t_mux + t_sum,                    M_opt = √(N·t_mux/t_c)
√ select       sizes M, M+r, M+2r, … (r = t_mux/t_c);  P ≈ √(2N/r);  t ≈ t_setup + M·t_c + √(2N)·t_mux + t_sum
Lookahead      C_k = G_k + P_k·C_{k−1};  group G_{3:0}, P_{3:0};  levels log_r N
Dot operator   (G,P)∘(G',P') = (G + P·G', P·P'), associative
Prefix         Kogge–Stone log2N levels, N·log2N − N + 1 cells; Brent–Kung 2log2N − 1 levels, 2N − 2 − log2N cells
Array mult     t ≈ [(M−1)+(N−2)]·t_carry + (N−1)·t_sum + t_and
Carry-save     t ≈ t_and + (N−1)·t_carry + t_merge
Wallace        levels for N rows: 3→1, 4→2, 6→3, 9→4, 13→5, 19→6, 28→7, 42→8, 63→9
Booth radix 4  d = −2·y_{2i+1} + y_{2i} + y_{2i−1};  N/2 partial products of 0, ±X, ±2X
Shifters       barrel N·M devices, 1 level, decoded shift;  log 2·N·log2M devices, log2M levels
Power          P = α·C·V²·f; parallel/pipelined + lower V_DD keeps throughput at lower power
```

## Check yourself

Why does a carry-save tree stop at two vectors? That is enough for one final carry-propagating addition without each intermediate layer waiting for a ripple.

### Practice problems

**1. (Recall.)** For A = 1, B = 0, Ci = 1 give G, P, D, S and C_o, then verify the inverting property for this input.

**Solution.** G = A·B = 0, P = A ⊕ B = 1, D = A'·B' = 0. C_o = G + P·Ci = 1, S = P ⊕ Ci = 0. Inverted inputs A = 0, B = 1, Ci = 0: S = 0 ⊕ 1 ⊕ 0 = 1 = S̄ and C_o = majority(0, 1, 0) = 0 = C̄_o, as the property predicts.

**2. (Ripple versus Manchester.)** A 4-bit adder uses mirror-adder cells with t_carry = 0.4 ns and t_sum = 0.6 ns. An alternative 4-bit Manchester chain has R = 4 kΩ per switch and C = 25 fF per node, followed by a 0.6 ns sum stage. Which is faster?

**Solution.** Ripple: (4 − 1)·0.4 + 0.6 = 1.8 ns. Manchester: 0.69·4 kΩ·25 fF·(4·5/2) = 0.69·100 ps·10 = 0.69 ns, plus 0.6 ns sum = 1.29 ns. The Manchester chain is faster for this short word. At 8 bits it gives 0.69·100 ps·36 + 0.6 = 3.08 ns against 7·0.4 + 0.6 = 3.4 ns for ripple, a much smaller lead; at 16 bits it gives 0.69·100 ps·136 + 0.6 = 9.98 ns against 6.6 ns, so it loses. The quadratic growth is why Manchester chains are kept to about 4 bits and buffered.

**3. (Bypass block size.)** A 48-bit carry-bypass adder has t_setup = t_sum = 1 ns, t_carry = 0.5 ns, t_bypass = 1 ns. Find the optimal block size and the delay with the best integer M that divides 48.

**Solution.** M_opt = √(48·1/(2·0.5)) = √48 ≈ 6.9. Divisors near it: M = 6 gives 1 + 6·0.5 + (8 − 1)·1 + 5·0.5 + 1 = 1 + 3 + 7 + 2.5 + 1 = 14.5 ns; M = 8 gives 1 + 4 + 5 + 3.5 + 1 = 14.5 ns. Either is optimal (14.5 ns), versus ripple 1 + 47·0.5 + 1 = 25.5 ns.

**4. (Square-root select with a fast mux.)** In a square-root carry-select adder t_carry = 2 units and t_mux = 1 unit. The first block has 4 bits. What sizes may the next blocks have, and how many blocks cover 32 bits?

**Solution.** s_k = M + k·(t_mux/t_carry) = 4 + k/2, rounded down so the block is never late: 4, 4, 5, 5, 6, 6, 7, …. Cumulative: 4, 8, 13, 18, 24, 30, 37. Seven blocks are needed, the last truncated to 2 bits. Check block 2 (5 bits): local ready at t_setup + 10, carry arrives at t_setup + 4·2 + 2·1 = t_setup + 10, just in time.

**5. (Lookahead expansion.)** Write C2 for a 3-bit lookahead unit and evaluate it for A = 011, B = 001, Cin = 0 (bit 0 is the rightmost).

**Solution.** C2 = G2 + P2·G1 + P2·P1·G0 + P2·P1·P0·Cin. Bitwise: bit 0: A = 1, B = 1 → G0 = 1, P0 = 0; bit 1: A = 1, B = 0 → G1 = 0, P1 = 1; bit 2: A = 0, B = 0 → G2 = 0, P2 = 0. C2 = 0 + 0 + 0·1·1 + 0 = 0. Check: 3 + 1 = 4 = 100₂, so the carry out of bit 2 (into bit 3) is 0 and C1 = G1 + P1·G0 = 1 (the carry into bit 2 is 1, producing the 1 in position 2). ✓

**6. (Prefix adder sizing.)** For a 32-bit adder compare Kogge–Stone and Brent–Kung in levels and dot cells. Which would you pick for a dense bit-sliced datapath and why?

**Solution.** Kogge–Stone: log₂32 = 5 levels, 32·5 − 32 + 1 = 129 cells. Brent–Kung: 2·5 − 1 = 9 levels, 2·32 − 2 − 5 = 57 cells. Brent–Kung needs fewer than half the cells and far fewer long horizontal wires (Kogge–Stone's last level has 16-bit-long wires in every slice), so it fits a bit-sliced layout better, at the cost of about 4 extra levels of delay. Pick Kogge–Stone only when delay dominates and the wiring tracks are available.

**7. (Booth.)** Recode Y = +29 (8-bit) with radix-4 Booth and multiply by X = 5.

**Solution.** Y = 00011101. Triplets with y_{−1} = 0: (y1 y0 y−1) = 0 1 0 → +1; (y3 y2 y1) = 1 1 0 → −1; (y5 y4 y3) = 0 1 1 → +2; (y7 y6 y5) = 0 0 0 → 0. Check: 1 − 4 + 2·16 + 0 = 29 ✓. Product: 5·1 − 5·4 + 10·16 + 0 = 5 − 20 + 160 = 145 = 5 × 29 ✓. Three nonzero partial products instead of four ones in Y.

**8. (Multiplier delay.)** For a 16 × 16 multiplier with t_and = 0.3 ns, t_carry = 0.5 ns, t_sum = 0.7 ns, compare the array multiplier with a carry-save multiplier using a 16-bit ripple merge (take t_merge = 15·t_carry and use t_carry for each carry-save row).

**Solution.** Array: [(15) + (14)]·0.5 + 15·0.7 + 0.3 = 14.5 + 10.5 + 0.3 = 25.3 ns. Carry-save: 0.3 + 15·0.5 + 15·0.5 = 0.3 + 7.5 + 7.5 = 15.3 ns. (If each carry-save row actually costs t_sum = 0.7 ns, the middle term becomes 10.5 ns and the total 18.3 ns, still clearly faster.) A faster merger would cut the last 7.5 ns further.

**9. (Shifter choice.)** A 64-bit datapath needs shifts of 0 to 63 positions. Compare barrel and logarithmic shifters by pass-device count and series devices in the signal path.

**Solution.** Barrel: 64·64 = 4096 devices, one device in series, plus a 6-to-64 decoder and 64 control lines crossing each slice. Logarithmic: 2·64·6 = 768 devices, six devices in series (buffers needed between some stages), driven directly by the 6-bit shift amount. The logarithmic shifter is the clear choice at this width.

**10. (Voltage scaling.)** With the delay model of worked example 5, a datapath at 5 V is three times faster than needed. Ignoring overheads, roughly what supply would just meet timing and how much power is saved at the same clock?

**Solution.** Solve V/(V − 0.8)² = 3·5/4.2² = 0.850. Trying V = 2.6: 2.6/1.8² = 0.802 (too fast); V = 2.5: 2.5/1.7² = 0.865 (slightly too slow); so V ≈ 2.52 V. Power ratio at equal f and capacitance: (2.52/5)² ≈ 0.25, a 75 % saving.

## Paired lab

Verify carry-save compression on all small inputs. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/07-arithmetic.py)
- [Rust](../examples/rust/07-arithmetic.rs)

- [Carry-save RTL](../examples/rtl/carry_save.sv) and [simulation instructions](../examples/rtl/README.md).
